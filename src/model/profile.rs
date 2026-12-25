//! Multi-file profile model with three-layer (group → file → entry) tree.

use std::path::PathBuf;

use crate::model::{Entry, ShellType};
use crate::utils::text::TextFormat;

/// Item in the flat visible list for TUI navigation.
#[derive(Debug, Clone, PartialEq)]
pub enum ListItem {
    DirHeader(usize),    // index into ShellProfile.tree (must be Dir)
    FileHeader(usize),   // index into ShellProfile.files
    Entry(usize, usize), // (file_index, entry_index)
}

/// A single configuration file with its parsed entries.
pub struct ProfileFile {
    pub path: PathBuf,
    pub entries: Vec<Entry>,
    /// Text last read from or written to disk; `entries` holds the current state.
    pub content: String,
    /// Bytes last read from or written to disk. A difference from the file on disk
    /// means another program changed it.
    pub disk: Option<Vec<u8>>,
    pub expanded: bool,
    pub dirty: bool,
    pub exists: bool,
    pub writable: bool,
    /// Display string from path_resolver (may contain "(varname)" suffix).
    pub display_label: String,
    /// On-disk encoding and line endings, replayed on save.
    pub format: TextFormat,
    /// Set when the file could not be read or decoded; the file is shown read-only and never written.
    pub load_error: Option<String>,
}

/// Top-level tree node. Groups bundle multiple files from a glob/dir/var
/// pattern; standalone Files have no Group parent.
pub enum TreeNode {
    Dir(DirGroup),
    File(usize), // index into ShellProfile.files
}

/// A top-level group bundling files from a single pattern (glob, dir, or
/// var that resolves to either). Identity = `source_pattern` (used as the
/// removal key when the user presses `d` on a group header).
pub struct DirGroup {
    pub source_pattern: String,
    pub display_label: String,
    pub file_indices: Vec<usize>,
    pub expanded: bool,
}

pub struct ShellProfile {
    pub shell_type: ShellType,
    pub files: Vec<ProfileFile>,
    pub tree: Vec<TreeNode>,
}

/// `Entry.value` is in separator format (N lines = N-1 `\n`); file text needs
/// terminator format (each entry value terminated by `\n`).
fn entries_text(entries: &[Entry]) -> String {
    let mut text = String::new();
    for entry in entries {
        text.push_str(&entry.value);
        text.push('\n');
    }
    text
}

impl ProfileFile {
    pub fn new(path: PathBuf, exists: bool, display_label: String) -> Self {
        Self {
            path,
            entries: Vec::new(),
            content: String::new(),
            disk: None,
            expanded: false,
            dirty: false,
            exists,
            writable: true,
            display_label,
            format: TextFormat::default(),
            load_error: None,
        }
    }

    /// Convenience constructor for tests: create a file with known entries.
    pub fn new_with_entries(path: PathBuf, entries: Vec<Entry>, expanded: bool) -> Self {
        let exists = true;
        let display_label = path.to_string_lossy().to_string();
        let content = entries_text(&entries);
        Self {
            path,
            entries,
            content,
            disk: None,
            expanded,
            dirty: false,
            exists,
            writable: true,
            display_label,
            format: TextFormat::default(),
            load_error: None,
        }
    }

    /// Read and parse this file from disk. Unreadable and undecodable files are kept
    /// read-only with `load_error` set instead of aborting the whole load.
    pub fn load_from_disk(&mut self, parser: &dyn crate::parser::Parser, fi: usize) {
        let decoded = std::fs::read(&self.path)
            .map_err(anyhow::Error::from)
            .and_then(|bytes| TextFormat::decode(&bytes).map(|text| (text, bytes)));
        match decoded {
            Ok(((content, format), bytes)) => {
                // An empty file has no entries (the parser yields one blank row for "")
                self.entries = if content.is_empty() {
                    Vec::new()
                } else {
                    parser.parse(&content).entries
                };
                for e in &mut self.entries {
                    e.file_index = fi;
                }
                self.content = content;
                self.disk = Some(bytes);
                self.format = format;
                self.load_error = None;
            }
            Err(e) => {
                self.entries.clear();
                self.content.clear();
                self.disk = None;
                self.load_error = Some(format!("{}: {}", self.path.display(), e));
            }
        }
        self.refresh_writable();
    }

    /// Recompute `writable`, the single rule for whether this file may be edited:
    /// it exists, was loaded without error, and its permissions allow writing.
    pub fn refresh_writable(&mut self) {
        self.writable = self.exists
            && self.load_error.is_none()
            && crate::utils::path::check_writable(&self.path);
    }

    /// Text the current entries would be saved as (before encoding).
    pub fn current_text(&self) -> String {
        entries_text(&self.entries)
    }

    /// Set `dirty` by comparing the entries with what is on disk.
    pub fn refresh_dirty(&mut self) {
        let current = self.current_text();
        // `content` lacks the last newline when the file does; saving replays that
        self.dirty =
            current != self.content && current.strip_suffix('\n') != Some(self.content.as_str());
    }

    /// Whether another program changed, created or removed the file since wenv last
    /// read or wrote it.
    pub fn changed_on_disk(&self) -> bool {
        match std::fs::read(&self.path) {
            Ok(bytes) => self.disk.as_ref() != Some(&bytes),
            Err(e) => e.kind() != std::io::ErrorKind::NotFound || self.disk.is_some(),
        }
    }

    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// Recalculate line_number / end_line / name for all entries.
    pub fn recalculate_line_numbers(&mut self) {
        let mut current_line = 1usize;
        for entry in &mut self.entries {
            let line_count = entry.value.split('\n').count();
            entry.line_number = Some(current_line);
            let end = current_line + line_count - 1;
            entry.end_line = if end > current_line {
                Some(end)
            } else {
                entry.line_number
            };

            match entry.entry_type {
                crate::model::EntryType::Comment => {
                    entry.name = if end > current_line {
                        format!("#L{}-L{}", current_line, end)
                    } else {
                        format!("#L{}", current_line)
                    };
                }
                crate::model::EntryType::Code => {
                    entry.name = if end > current_line {
                        format!("L{}-L{}", current_line, end)
                    } else {
                        format!("L{}", current_line)
                    };
                }
                _ => {}
            }
            current_line = end + 1;
        }
    }

    /// Tilde-collapsed display name (for legacy callers; new code uses display_label).
    pub fn display_name(&self) -> String {
        if !self.display_label.is_empty() {
            return self.display_label.clone();
        }
        let path_str = self.path.to_string_lossy();
        if let Some(home) = dirs::home_dir() {
            let home_str = home.to_string_lossy();
            if path_str.starts_with(home_str.as_ref()) {
                return format!("~{}", &path_str[home_str.len()..]);
            }
        }
        path_str.to_string()
    }
}

impl ShellProfile {
    pub fn build_visible_list(&self) -> Vec<ListItem> {
        let mut items = Vec::new();
        for (ti, node) in self.tree.iter().enumerate() {
            match node {
                TreeNode::Dir(g) => {
                    items.push(ListItem::DirHeader(ti));
                    if g.expanded {
                        for &fi in &g.file_indices {
                            items.push(ListItem::FileHeader(fi));
                            if self.files[fi].expanded {
                                for ei in 0..self.files[fi].entries.len() {
                                    items.push(ListItem::Entry(fi, ei));
                                }
                            }
                        }
                    }
                }
                TreeNode::File(fi) => {
                    items.push(ListItem::FileHeader(*fi));
                    if self.files[*fi].expanded {
                        for ei in 0..self.files[*fi].entries.len() {
                            items.push(ListItem::Entry(*fi, ei));
                        }
                    }
                }
            }
        }
        items
    }

    pub fn build_visible_list_filtered(
        &self,
        matched_files: &std::collections::HashSet<usize>,
        matched_entries: &std::collections::HashSet<(usize, usize)>,
    ) -> Vec<ListItem> {
        let mut items = Vec::new();
        for (ti, node) in self.tree.iter().enumerate() {
            match node {
                TreeNode::Dir(g) => {
                    let any_match = g.file_indices.iter().any(|fi| matched_files.contains(fi));
                    if !any_match {
                        continue;
                    }
                    items.push(ListItem::DirHeader(ti));
                    if g.expanded {
                        for &fi in &g.file_indices {
                            if !matched_files.contains(&fi) {
                                continue;
                            }
                            items.push(ListItem::FileHeader(fi));
                            if self.files[fi].expanded {
                                for ei in 0..self.files[fi].entries.len() {
                                    if matched_entries.contains(&(fi, ei)) {
                                        items.push(ListItem::Entry(fi, ei));
                                    }
                                }
                            }
                        }
                    }
                }
                TreeNode::File(fi) => {
                    if !matched_files.contains(fi) {
                        continue;
                    }
                    items.push(ListItem::FileHeader(*fi));
                    if self.files[*fi].expanded {
                        for ei in 0..self.files[*fi].entries.len() {
                            if matched_entries.contains(&(*fi, ei)) {
                                items.push(ListItem::Entry(*fi, ei));
                            }
                        }
                    }
                }
            }
        }
        items
    }

    /// Put a file that is no longer on disk back into the group for `pattern`.
    pub fn restore_group_file(&mut self, mut file: ProfileFile, pattern: String, label: String) {
        file.exists = file.path.exists();
        file.refresh_writable();

        let group = self
            .tree
            .iter()
            .position(|n| matches!(n, TreeNode::Dir(g) if g.source_pattern == pattern));
        // A folder that is gone was loaded as one missing file; this file takes its place
        let folder = PathBuf::from(path_resolver::expand_env_vars(
            &path_resolver::expand_tilde(&pattern),
        ));
        let stand_in = self
            .tree
            .iter()
            .position(|n| matches!(n, TreeNode::File(fi) if self.files[*fi].path == folder));

        let new_group = |fi| {
            TreeNode::Dir(DirGroup {
                source_pattern: pattern,
                display_label: label,
                file_indices: vec![fi],
                expanded: true,
            })
        };
        let fi = match (group, stand_in) {
            (None, Some(ti)) => {
                let TreeNode::File(fi) = self.tree[ti] else {
                    unreachable!("matched as a file above");
                };
                self.files[fi] = file;
                self.tree[ti] = new_group(fi);
                fi
            }
            (group, _) => {
                let fi = self.files.len();
                self.files.push(file);
                match group.map(|ti| &mut self.tree[ti]) {
                    Some(TreeNode::Dir(g)) => {
                        let files = &self.files;
                        let at = g
                            .file_indices
                            .partition_point(|&i| files[i].path < files[fi].path);
                        g.file_indices.insert(at, fi);
                    }
                    _ => self.tree.push(new_group(fi)),
                }
                fi
            }
        };
        for e in &mut self.files[fi].entries {
            e.file_index = fi;
        }
    }

    pub fn total_entries(&self) -> usize {
        self.files.iter().map(|f| f.entries.len()).sum()
    }

    pub fn any_dirty(&self) -> bool {
        self.files.iter().any(|f| f.dirty)
    }

    pub fn dirty_files(&self) -> Vec<&ProfileFile> {
        self.files.iter().filter(|f| f.dirty).collect()
    }

    pub fn toggle_all(&mut self, expanded: bool) {
        for f in &mut self.files {
            f.expanded = expanded;
        }
        for n in &mut self.tree {
            if let TreeNode::Dir(g) = n {
                g.expanded = expanded;
            }
        }
    }

    /// Build a ShellProfile where every file maps to a top-level TreeNode::File.
    /// Convenience for tests and legacy construction.
    pub fn from_files(shell_type: ShellType, files: Vec<ProfileFile>) -> Self {
        let tree = (0..files.len()).map(TreeNode::File).collect();
        Self {
            shell_type,
            files,
            tree,
        }
    }
}

use crate::config::path_resolver::{self, ResolvedPattern};
use crate::model::Config;
use crate::parser::get_parser;

fn derive_file_display_in_group(path: &std::path::Path, original: &str) -> String {
    let tilde = {
        let s = path.to_string_lossy();
        if let Some(home) = dirs::home_dir() {
            let h = home.to_string_lossy();
            if s.starts_with(h.as_ref()) {
                format!("~{}", &s[h.len()..])
            } else {
                s.into_owned()
            }
        } else {
            s.into_owned()
        }
    };

    use crate::config::path_resolver::{VAR_UNIX_RE, VAR_WIN_RE};
    let var_bearing = VAR_UNIX_RE.is_match(original) || VAR_WIN_RE.is_match(original);
    if !var_bearing {
        return tilde;
    }

    let prefix = if let Some(idx) = original.rfind('/') {
        original[..idx].to_string()
    } else {
        original.to_string()
    };

    let basename = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let var_form = if prefix.ends_with('/') {
        format!("{}{}", prefix, basename)
    } else {
        format!("{}/{}", prefix, basename)
    };

    format!("{} ({})", tilde, var_form)
}

pub fn load_shell_profile(config: &Config, shell_type: ShellType) -> anyhow::Result<ShellProfile> {
    let shell_key = shell_type.config_key();
    let file_configs = config
        .files
        .get(shell_key)
        .ok_or_else(|| anyhow::anyhow!("No file list for {}", shell_key))?;

    let resolved = path_resolver::resolve_patterns(&file_configs.paths);
    let parser = get_parser(shell_type);

    let mut files: Vec<ProfileFile> = Vec::new();
    let mut tree: Vec<TreeNode> = Vec::new();
    let mut seen_paths: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();

    for rp in resolved {
        append_resolved_pattern(rp, parser.as_ref(), &mut files, &mut tree, &mut seen_paths);
    }

    Ok(ShellProfile {
        shell_type,
        files,
        tree,
    })
}

/// Append a single resolved pattern into the running `files`/`tree`/`seen`
/// collections, returning the indices of the files newly appended.
///
/// Shared by the initial profile load (`load_shell_profile`) and the TUI
/// add-file flow so both classify File vs Dir patterns identically. Newly
/// created files default to `expanded = false`; callers may override.
pub(crate) fn append_resolved_pattern(
    rp: ResolvedPattern,
    parser: &dyn crate::parser::Parser,
    files: &mut Vec<ProfileFile>,
    tree: &mut Vec<TreeNode>,
    seen: &mut std::collections::HashSet<PathBuf>,
) -> Vec<usize> {
    let mut new_indices: Vec<usize> = Vec::new();
    match rp {
        ResolvedPattern::File {
            path,
            exists,
            display,
            ..
        } => {
            if seen.contains(&path) {
                return new_indices; // dedup
            }
            seen.insert(path.clone());
            let fi = files.len();
            let mut pf = ProfileFile::new(path.clone(), exists, display);
            if exists {
                pf.load_from_disk(parser, fi);
            } else {
                pf.refresh_writable();
            }
            pf.expanded = false;
            files.push(pf);
            tree.push(TreeNode::File(fi));
            new_indices.push(fi);
        }
        ResolvedPattern::Dir {
            original,
            display,
            files: dir_files,
        } => {
            let mut indices: Vec<usize> = Vec::new();
            for (path, exists) in dir_files {
                if seen.contains(&path) {
                    continue; // dedup
                }
                seen.insert(path.clone());
                let fi = files.len();
                let mut pf = ProfileFile::new(
                    path.clone(),
                    exists,
                    derive_file_display_in_group(&path, &original),
                );
                if exists {
                    pf.load_from_disk(parser, fi);
                } else {
                    pf.refresh_writable();
                }
                pf.expanded = false;
                files.push(pf);
                indices.push(fi);
            }
            new_indices.extend(&indices);
            tree.push(TreeNode::Dir(DirGroup {
                source_pattern: original,
                display_label: display,
                file_indices: indices,
                expanded: false,
            }));
        }
    }
    new_indices
}
