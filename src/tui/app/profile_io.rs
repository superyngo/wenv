//! Profile reload, file save, pattern registration, and undo/redo handling.

use anyhow::Result;

use std::collections::{HashMap, HashSet};

use crate::model::profile::{ListItem, ProfileFile, TreeNode};
use crate::tui::app::TuiApp;

impl TuiApp {
    /// Append a config pattern (plain file, glob, directory, or var-bearing
    /// form) and load the file(s) it resolves to. Mirrors `load_shell_profile`
    /// so the `a` key supports every format the config file accepts.
    pub(super) fn add_pattern_to_config_and_profile(
        &mut self,
        raw_path: String,
    ) -> anyhow::Result<()> {
        let shell_key = self.shell_key.clone();
        let files_config = self
            .config
            .files
            .entry(shell_key)
            .or_insert_with(|| crate::model::FilesConfig { paths: vec![] });
        files_config.paths.push(raw_path.clone());
        let expected = files_config.paths.clone();
        if let Err(e) = self.config.save() {
            if let Some(fc) = self.config.files.get_mut(&self.shell_key) {
                fc.paths.pop();
            }
            return Err(e);
        }

        // Dedup new files against everything already loaded.
        let mut seen: std::collections::HashSet<std::path::PathBuf> =
            self.profile.files.iter().map(|f| f.path.clone()).collect();

        let parser = crate::parser::get_parser(self.profile.shell_type);
        let resolved = crate::config::path_resolver::resolve_patterns(&[raw_path]);

        let mut new_indices: Vec<usize> = Vec::new();
        for rp in resolved {
            new_indices.extend(crate::model::profile::append_resolved_pattern(
                rp,
                parser.as_ref(),
                &mut self.profile.files,
                &mut self.profile.tree,
                &mut seen,
            ));
        }

        // Expand the freshly added node(s)
        if let Some(last) = self.profile.tree.last_mut() {
            match last {
                crate::model::profile::TreeNode::File(_) => {}
                crate::model::profile::TreeNode::Dir(g) => g.expanded = true,
            }
        }
        for &fi in &new_indices {
            self.profile.files[fi].expanded = true;
        }

        self.rebuild_list();
        self.message = Some(match new_indices.len() {
            0 => self.messages.get("msg_pattern_added_zero").into(),
            1 => self.messages.get("msg_file_added_to_config").into(),
            n => self.messages.fmt("msg_pattern_added_files", &[&n]),
        });
        let errors: Vec<String> = new_indices
            .iter()
            .filter_map(|&fi| self.profile.files[fi].load_error.clone())
            .collect();
        if !errors.is_empty() {
            self.message = Some(
                self.messages
                    .fmt("msg_skipped_read_only", &[&errors.join("; ")]),
            );
        }

        // Saving also took in paths another program added
        if self.config.files.get(&self.shell_key).map(|f| &f.paths) != Some(&expected) {
            let text = self.message.take().unwrap_or_default();
            self.selection.clear();
            self.reload_profile()?;
            self.prepend_message(text);
        }
        Ok(())
    }

    /// Take back a change to the path list that could not be saved.
    pub(super) fn restore_config_paths(&mut self, paths: Vec<String>) {
        if let Some(files_config) = self.config.files.get_mut(&self.shell_key) {
            files_config.paths = paths;
        }
    }

    pub(super) fn reload_profile(&mut self) -> Result<()> {
        // Load first: a failure must leave the current files and their unsaved edits alone
        let mut new_profile =
            crate::model::profile::load_shell_profile(&self.config, self.profile.shell_type)?;

        let old_file_expanded: HashMap<std::path::PathBuf, bool> = self
            .profile
            .files
            .iter()
            .map(|f| (f.path.clone(), f.expanded))
            .collect();
        let old_dir_expanded: HashMap<String, bool> = self
            .profile
            .tree
            .iter()
            .filter_map(|n| match n {
                TreeNode::Dir(g) => Some((g.source_pattern.clone(), g.expanded)),
                _ => None,
            })
            .collect();

        // Group of each file, as (pattern, label)
        let mut old_groups: HashMap<std::path::PathBuf, (String, String)> = HashMap::new();
        for n in &self.profile.tree {
            if let TreeNode::Dir(g) = n {
                for &fi in &g.file_indices {
                    old_groups.insert(
                        self.profile.files[fi].path.clone(),
                        (g.source_pattern.clone(), g.display_label.clone()),
                    );
                }
            }
        }

        let old_path_set: HashSet<std::path::PathBuf> =
            self.profile.files.iter().map(|f| f.path.clone()).collect();
        let mut dirty_snapshot: HashMap<std::path::PathBuf, ProfileFile> = HashMap::new();
        let mut clean_disk: HashMap<std::path::PathBuf, Option<Vec<u8>>> = HashMap::new();
        let old_files = std::mem::take(&mut self.profile.files);
        for f in old_files {
            if f.dirty {
                dirty_snapshot.insert(f.path.clone(), f);
            } else {
                clean_disk.insert(f.path, f.disk);
            }
        }

        for f in &mut new_profile.files {
            if let Some(&e) = old_file_expanded.get(&f.path) {
                f.expanded = e;
            }
        }
        for n in &mut new_profile.tree {
            if let TreeNode::Dir(g) = n {
                if let Some(&e) = old_dir_expanded.get(&g.source_pattern) {
                    g.expanded = e;
                }
            }
        }

        for (new_fi, nf) in new_profile.files.iter_mut().enumerate() {
            if let Some(mut old_pf) = dirty_snapshot.remove(&nf.path) {
                for e in &mut old_pf.entries {
                    e.file_index = new_fi;
                }
                nf.entries = old_pf.entries;
                // Keep the state the edits started from, so saving still notices a file
                // that another program changed meanwhile
                nf.content = old_pf.content;
                nf.disk = old_pf.disk;
                nf.format = old_pf.format;
                nf.dirty = true;
            }
        }

        // A group lists only files on disk, so one deleted by another program was not
        // found again. Keep it while its edits are unsaved and its group is configured.
        let configured = self.config.files.get(&self.shell_key);
        let mut missing: Vec<ProfileFile> = dirty_snapshot.into_values().collect();
        missing.sort_by(|a, b| a.path.cmp(&b.path));
        for pf in missing {
            if let Some((pattern, label)) = old_groups.remove(&pf.path) {
                if configured.is_some_and(|fc| fc.paths.contains(&pattern)) {
                    new_profile.restore_group_file(pf, pattern, label);
                }
            }
        }

        let new_path_set: HashSet<std::path::PathBuf> =
            new_profile.files.iter().map(|f| f.path.clone()).collect();
        if old_path_set != new_path_set {
            self.clear_undo_history("msg_undo_cleared_file_set");
        } else if new_profile
            .files
            .iter()
            .any(|f| clean_disk.get(&f.path).is_some_and(|old| *old != f.disk))
        {
            self.clear_undo_history("msg_undo_cleared_content");
        }

        self.profile = new_profile;
        self.visible_items = self.profile.build_visible_list();
        if self.cursor >= self.visible_items.len() {
            self.cursor = self.visible_items.len().saturating_sub(1);
        }
        Ok(())
    }

    pub(super) fn action_undo(&mut self) {
        if let Some(snapshot) = self.undo_stack.pop_back() {
            let current = crate::tui::operations::take_snapshot(&self.profile);
            self.redo_stack.push(current);
            crate::tui::operations::restore_snapshot(&mut self.profile, snapshot);
            self.selection.clear();
            self.rebuild_list();
            let remaining = self.undo_stack.len();
            self.message = Some(self.messages.fmt("msg_undone_left", &[&remaining]));
        } else {
            self.message = Some(self.messages.get("tui_msg_nothing_to_undo").into());
        }
    }

    pub(super) fn action_redo(&mut self) {
        if let Some(snapshot) = self.redo_stack.pop() {
            let current = crate::tui::operations::take_snapshot(&self.profile);
            self.undo_stack.push_back(current);
            if self.undo_stack.len() > crate::tui::operations::MAX_UNDO_HISTORY {
                self.undo_stack.pop_front();
            }
            crate::tui::operations::restore_snapshot(&mut self.profile, snapshot);
            self.selection.clear();
            self.rebuild_list();
            let remaining = self.redo_stack.len();
            self.message = Some(self.messages.fmt("msg_redone_left", &[&remaining]));
        } else {
            self.message = Some(self.messages.get("msg_nothing_to_redo").into());
        }
    }

    /// Save all dirty files. Those changed by another program are written only when listed
    /// in `overwrite`; otherwise the user is asked about them.
    pub(super) fn action_save(&mut self, overwrite: &[std::path::PathBuf]) {
        let report = crate::tui::operations::save_dirty_files(
            &mut self.profile,
            &self.config.backup_dir(),
            overwrite,
        );
        let list = |paths: &[std::path::PathBuf]| {
            let names: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
            names.join(", ")
        };
        let mut parts: Vec<String> = Vec::new();
        for (path, reason) in &report.failed {
            let reason = reason
                .as_deref()
                .unwrap_or(self.messages.get("msg_file_read_only"));
            let detail = format!("{}: {}", path.display(), reason);
            parts.push(self.messages.fmt("msg_save_error", &[&detail]));
        }
        if !report.saved.is_empty() {
            parts.push(
                self.messages
                    .fmt("msg_saved_files", &[&list(&report.saved)]),
            );
        }
        if !report.changed.is_empty() {
            parts.push(
                self.messages
                    .fmt("msg_overwrite_prompt", &[&list(&report.changed)]),
            );
            self.pending_overwrite = report.changed;
            self.previous_mode = Some(self.mode.clone());
            self.mode = crate::tui::state::AppMode::ConfirmOverwrite;
            // Shown in a popup, one line each
            self.message = Some(parts.join("\n"));
            return;
        }
        self.message = Some(if parts.is_empty() {
            self.messages.get("msg_no_unsaved_changes").into()
        } else {
            parts.join(" · ")
        });
    }

    /// Drop the undo history, saying so when there was any.
    pub(super) fn clear_undo_history(&mut self, message_key: &'static str) {
        if !self.undo_stack.is_empty() || !self.redo_stack.is_empty() {
            self.message = Some(self.messages.get(message_key).into());
        }
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    /// Show `text`, followed by a message already set in this action (a reload note).
    pub(super) fn prepend_message(&mut self, text: String) {
        self.message = Some(match self.message.take() {
            Some(note) => format!("{text} · {note}"),
            None => text,
        });
    }

    /// Warning to append to a prompt when any of these files has unsaved edits.
    fn unsaved_warning(&self, mut files: impl Iterator<Item = usize>) -> &'static str {
        if files.any(|fi| self.profile.files[fi].dirty) {
            self.messages.get("msg_unsaved_edits_lost")
        } else {
            ""
        }
    }

    pub(super) fn action_delete(&mut self) -> Result<()> {
        if let Some(ListItem::DirHeader(ti)) = self.visible_items.get(self.cursor) {
            let ti = *ti;
            if let Some(TreeNode::Dir(g)) = self.profile.tree.get(ti) {
                let pattern = g.source_pattern.clone();
                let file_count = g.file_indices.len();
                let unsaved = self.unsaved_warning(g.file_indices.iter().copied());
                self.pending_remove_group_pattern = Some(pattern.clone());
                self.previous_mode = Some(self.mode.clone());
                self.mode = crate::tui::state::AppMode::ConfirmRemoveGroup;
                self.message = Some(self.messages.fmt(
                    "msg_remove_group_prompt",
                    &[&pattern, &file_count, &unsaved],
                ));
            }
        } else if let Some(ListItem::FileHeader(fi)) = self.visible_items.get(self.cursor) {
            let fi = *fi;
            // A file inside a directory group isn't its own config entry, so
            // "remove from config" doesn't apply — delete the real file instead
            // (moved to trash, recoverable). Standalone file headers keep the
            // config-removal behavior below.
            if self.group_index_of_file(fi).is_some() {
                let name = self.profile.files[fi]
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| self.profile.files[fi].path.display().to_string());
                self.pending_delete_file_fi = Some(fi);
                self.previous_mode = Some(self.mode.clone());
                self.mode = crate::tui::state::AppMode::ConfirmDeleteFile;
                let unsaved = self.unsaved_warning(std::iter::once(fi));
                self.message = Some(
                    self.messages
                        .fmt("msg_move_file_trash_prompt", &[&name, &unsaved]),
                );
                return Ok(());
            }
            let resolved_path = &self.profile.files[fi].path;

            let (raw_pattern, affected_files) =
                crate::tui::operations::find_matching_config_pattern(
                    &self.config,
                    &self.shell_key,
                    resolved_path,
                )
                .unwrap_or_else(|| {
                    (
                        resolved_path.display().to_string(),
                        vec![resolved_path.clone()],
                    )
                });

            let unsaved = self.unsaved_warning(
                (0..self.profile.files.len())
                    .filter(|&i| affected_files.contains(&self.profile.files[i].path)),
            );

            self.pending_remove_fi = Some(fi);
            self.previous_mode = Some(self.mode.clone());
            self.mode = crate::tui::state::AppMode::ConfirmRemoveFile;

            if affected_files.len() <= 1 {
                self.message = Some(
                    self.messages
                        .fmt("msg_remove_file_single_prompt", &[&raw_pattern, &unsaved]),
                );
            } else {
                let other_files: Vec<String> = affected_files
                    .iter()
                    .filter(|p| p.as_path() != resolved_path)
                    .map(|p| format!("  {}", p.display()))
                    .collect();
                self.message = Some(self.messages.fmt(
                    "msg_remove_file_multi_prompt",
                    &[&raw_pattern, &unsaved, &other_files.join("\n")],
                ));
            }
        } else {
            // Original entry deletion logic
            let targets = self.get_operation_targets();
            if !self.are_targets_writable(&targets) {
                self.message = Some(self.messages.get("msg_file_read_only").into());
                return Ok(());
            }
            if !targets.is_empty() {
                self.pending_undo = Some(crate::tui::operations::take_snapshot(&self.profile));
                self.previous_mode = Some(self.mode.clone());
                self.mode = crate::tui::state::AppMode::ConfirmDelete;
                let count = targets.len();
                self.message = Some(self.messages.fmt("msg_delete_entries_prompt", &[&count]));
            }
        }
        Ok(())
    }
}
