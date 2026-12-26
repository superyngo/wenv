//! TUI application state types

use crate::model::profile::{ShellProfile, TreeNode};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub enum AppMode {
    Normal,
    /// Typing filter query — navigation and entry operations are disabled.
    FilterInput,
    /// Browsing filtered results — normal navigation and operations apply.
    FilterActive,
    ShowingDetail,
    ShowingHelp,
    ConfirmDelete,
    ConfirmQuit,
    Moving,
    TextInput,
    ConfirmRemoveFile,
    ConfirmRemoveGroup,
    ConfirmCreateFile,
    /// Confirm moving a real on-disk file (a group member) to the trash.
    ConfirmDeleteFile,
    /// Confirm saving over files that another program changed.
    ConfirmOverwrite,
    MovingFile,
    SelectingSnippet,
    /// Editing a single-line entry's raw value in-place (no external editor).
    InlineEdit,
}

/// In-flight inline editor state. `buffer` is the entry's full raw value line
/// (separator format, never contains `\n`); `cursor` is the char index within it;
/// `scroll` is the horizontal viewport offset (first visible char) kept in sync
/// with the cursor so long values scroll within the VALUE column.
pub struct InlineEditState {
    pub fi: usize,
    pub ei: usize,
    pub buffer: String,
    pub cursor: usize,
    pub scroll: usize,
}

pub struct UndoSnapshot {
    pub file_states: Vec<(std::path::PathBuf, Vec<crate::model::Entry>)>, // (path, entries)
}

pub struct MoveState {
    pub source_items: Vec<(usize, usize)>, // (file_index, entry_index) of source entries (blue)
    pub insertion_cursor: usize,           // visible-list index for drop target (green)
    pub from_selection: bool,              // true if initiated from multi-selection
    pub cut: bool,                         // true = remove sources on drop (cut); false = copy
}

#[derive(Debug, Clone, PartialEq)]
pub enum InputPurpose {
    AddFilePath,
    /// Create a new file inside a directory group. `dir` is the base directory
    /// the file is created in; `pattern` is the group's source pattern (used to
    /// warn when the chosen name won't rejoin the group on reload).
    NewFileInDir {
        dir: std::path::PathBuf,
        pattern: String,
    },
}

pub struct TextInputState {
    pub prompt: String,
    pub value: String,
    pub cursor_pos: usize,
    pub purpose: InputPurpose,
}

/// Which files and groups are open, by path and source pattern: positions change when a
/// file moves.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ExpandedSnapshot {
    files: HashMap<PathBuf, bool>,
    dirs: HashMap<String, bool>,
}

impl ExpandedSnapshot {
    pub fn take(profile: &ShellProfile) -> Self {
        let files = profile.files.iter();
        let groups = profile.tree.iter().filter_map(|n| match n {
            TreeNode::Dir(g) => Some((g.source_pattern.clone(), g.expanded)),
            _ => None,
        });
        Self {
            files: files.map(|f| (f.path.clone(), f.expanded)).collect(),
            dirs: groups.collect(),
        }
    }

    /// Files and groups that are not in the snapshot stay as they are.
    pub fn restore(&self, profile: &mut ShellProfile) {
        for f in &mut profile.files {
            if let Some(&expanded) = self.files.get(&f.path) {
                f.expanded = expanded;
            }
        }
        for n in &mut profile.tree {
            if let TreeNode::Dir(g) = n {
                if let Some(&expanded) = self.dirs.get(&g.source_pattern) {
                    g.expanded = expanded;
                }
            }
        }
    }
}

pub struct FileMovingState {
    pub original_fi: usize,               // file index being moved
    pub insertion_cursor: usize,          // visible-list index for drop target
    pub saved_expanded: ExpandedSnapshot, // what was open before the move
}
