//! Entry manipulation operations

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use crate::model::profile::{ListItem, ProfileFile, ShellProfile};
use crate::model::Entry;
use crate::tui::state::UndoSnapshot;

pub const MAX_UNDO_HISTORY: usize = 20;

/// Push an undo snapshot onto the stack, clearing redo history.
/// If the stack exceeds MAX_UNDO_HISTORY, the oldest snapshot is discarded.
pub fn push_undo(
    undo_stack: &mut VecDeque<UndoSnapshot>,
    redo_stack: &mut Vec<UndoSnapshot>,
    snapshot: UndoSnapshot,
) {
    if undo_stack.len() >= MAX_UNDO_HISTORY {
        undo_stack.pop_front();
    }
    undo_stack.push_back(snapshot);
    redo_stack.clear();
}

/// Take an undo snapshot of the entries of all files
pub fn take_snapshot(profile: &ShellProfile) -> UndoSnapshot {
    UndoSnapshot {
        file_states: profile
            .files
            .iter()
            .map(|f| (f.path.clone(), f.entries.clone()))
            .collect(),
    }
}

/// Restore the entries from an undo snapshot. Files are matched by path, so the current
/// file order and tree stay as they are, and `dirty` is worked out against the disk
/// content rather than taken from the time of the snapshot.
pub fn restore_snapshot(profile: &mut ShellProfile, snapshot: UndoSnapshot) {
    for (path, entries) in snapshot.file_states {
        let Some(fi) = profile.files.iter().position(|f| f.path == path) else {
            continue;
        };
        let file = &mut profile.files[fi];
        file.entries = entries;
        for e in &mut file.entries {
            e.file_index = fi;
        }
        file.refresh_dirty();
    }
}

/// Delete entries identified by visible-list indices.
/// Returns the deleted entries.
pub fn delete_entries(
    profile: &mut ShellProfile,
    items: &[ListItem],
    indices: &[usize],
) -> Vec<Entry> {
    // Collect (file_index, entry_index) pairs, skip FileHeaders
    let mut targets: Vec<(usize, usize)> = Vec::new();
    for &idx in indices {
        if let Some(ListItem::Entry(fi, ei)) = items.get(idx) {
            targets.push((*fi, *ei));
        }
    }

    // Group by file_index
    let mut by_file: std::collections::HashMap<usize, Vec<usize>> =
        std::collections::HashMap::new();
    for (fi, ei) in &targets {
        by_file.entry(*fi).or_default().push(*ei);
    }

    let mut deleted = Vec::new();
    let affected_files: Vec<usize> = by_file.keys().cloned().collect();

    // Process each file, removing entries in reverse index order
    for (fi, mut entry_indices) in by_file {
        entry_indices.sort();
        entry_indices.dedup();
        // Remove in reverse order to preserve indices
        for &ei in entry_indices.iter().rev() {
            if ei < profile.files[fi].entries.len() {
                deleted.push(profile.files[fi].entries.remove(ei));
            }
        }
        profile.files[fi].dirty = true;
    }

    for fi in affected_files {
        profile.files[fi].recalculate_line_numbers();
    }

    deleted
}

/// Outcome of [`save_dirty_files`], per file.
#[derive(Debug, Default)]
pub struct SaveReport {
    pub saved: Vec<PathBuf>,
    /// Path and error (`None`: read-only); the file keeps its unsaved edits.
    pub failed: Vec<(PathBuf, Option<String>)>,
    /// Changed on disk by another program; not written, edits kept.
    pub changed: Vec<PathBuf>,
}

/// Save all dirty files; one failure does not stop the others. Files changed on disk by
/// another program are only written when listed in `overwrite`. Previous versions go to
/// `backup_dir`.
pub fn save_dirty_files(
    profile: &mut ShellProfile,
    backup_dir: &Path,
    overwrite: &[PathBuf],
) -> SaveReport {
    let mut report = SaveReport::default();
    for file in profile.files.iter_mut().filter(|f| f.dirty) {
        let path = file.path.clone();
        if file.load_error.is_some() || !crate::utils::path::check_writable(&path) {
            report.failed.push((path, None));
            continue;
        }
        if file.changed_on_disk() && !overwrite.contains(&path) {
            report.changed.push(path);
            continue;
        }

        file.recalculate_line_numbers();
        let content = file.current_text();
        let bytes = file.format.encode(&content);
        if let Err(e) = crate::utils::fs::atomic_write(&path, &bytes, Some(backup_dir)) {
            report.failed.push((path, Some(format!("{e:#}"))));
            continue;
        }
        file.content = content;
        file.disk = Some(bytes);
        file.exists = true;
        file.refresh_writable();
        file.dirty = false;
        report.saved.push(path);
    }
    report
}

/// Replace a single entry with zero or more parsed entries at the same position.
/// Returns the number of new entries inserted.
/// If new_entries is empty, the original entry is deleted.
pub fn replace_entry_with_parsed(
    file: &mut ProfileFile,
    entry_index: usize,
    new_entries: Vec<Entry>,
    file_index: usize,
) -> usize {
    file.entries.remove(entry_index);

    let count = new_entries.len();
    for (i, mut entry) in new_entries.into_iter().enumerate() {
        entry.file_index = file_index;
        file.entries.insert(entry_index + i, entry);
    }

    file.dirty = true;
    file.recalculate_line_numbers();
    count
}

/// Add "# " to all non-blank lines (including already-commented lines).
pub fn comment_value(value: &str) -> String {
    value
        .split('\n')
        .map(|line| {
            if line.trim().is_empty() {
                line.to_string()
            } else {
                format!("# {}", line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Remove leading "# " or "#" from non-blank lines.
pub fn uncomment_value(value: &str) -> String {
    value
        .split('\n')
        .map(|line| {
            if line.trim().is_empty() {
                line.to_string()
            } else if let Some(stripped) = line.strip_prefix("# ") {
                stripped.to_string()
            } else if let Some(stripped) = line.strip_prefix('#') {
                stripped.to_string()
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Given a resolved file path, find the raw config pattern that matches it
/// and return all files that pattern resolves to.
pub fn find_matching_config_pattern(
    config: &crate::model::Config,
    shell_key: &str,
    resolved_path: &std::path::Path,
) -> Option<(String, Vec<std::path::PathBuf>)> {
    let files_config = config.files.get(shell_key)?;
    for raw_pattern in &files_config.paths {
        let resolved =
            crate::config::path_resolver::resolve_patterns(std::slice::from_ref(raw_pattern));
        let all_paths: Vec<std::path::PathBuf> = resolved
            .iter()
            .flat_map(|rp| match rp {
                crate::config::path_resolver::ResolvedPattern::File { path, .. } => {
                    vec![path.clone()]
                }
                crate::config::path_resolver::ResolvedPattern::Dir { files, .. } => {
                    files.iter().map(|(p, _)| p.clone()).collect()
                }
            })
            .collect();
        if all_paths.iter().any(|p| p == resolved_path) {
            return Some((raw_pattern.clone(), all_paths));
        }
    }
    None
}
