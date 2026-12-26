//! Scenario tests for data safety: what reaches the disk, driven through key actions.

use super::*;
use crate::model::profile::{load_shell_profile, TreeNode};
use crate::model::{Config, FilesConfig, ShellType};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

struct Home {
    td: tempfile::TempDir,
}

impl Home {
    fn new() -> Self {
        Self {
            td: tempfile::tempdir().unwrap(),
        }
    }

    fn file(&self, name: &str, content: impl AsRef<[u8]>) -> PathBuf {
        let p = self.td.path().join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, content).unwrap();
        p
    }

    fn app(&self, paths: &[&Path]) -> TuiApp {
        let mut config = Config {
            source_path: self.td.path().join("cfg/config.toml"),
            ..Config::default()
        };
        let paths = paths.iter().map(|p| p.display().to_string()).collect();
        config.files.insert("bash".into(), FilesConfig { paths });
        config.save().unwrap();
        let mut profile = load_shell_profile(&config, ShellType::Bash).unwrap();
        profile.toggle_all(true);
        TuiApp::new(
            profile,
            crate::i18n::messages(),
            config,
            "bash".into(),
            vec![],
        )
        .unwrap()
    }
}

fn chmod(p: &Path, mode: u32) {
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode)).unwrap();
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap()
}

fn file_index(app: &TuiApp, p: &Path) -> usize {
    app.profile.files.iter().position(|f| f.path == p).unwrap()
}

fn go_to_header(app: &mut TuiApp, p: &Path) {
    let fi = file_index(app, p);
    app.cursor = app
        .visible_items
        .iter()
        .position(|it| *it == ListItem::FileHeader(fi))
        .unwrap();
}

fn go_to_entry(app: &mut TuiApp, p: &Path, ei: usize) {
    let fi = file_index(app, p);
    app.cursor = app
        .visible_items
        .iter()
        .position(|it| *it == ListItem::Entry(fi, ei))
        .unwrap();
}

/// Edit an entry of `p` in place, the way the inline editor commits it.
fn edit(app: &mut TuiApp, p: &Path, ei: usize, new: &str) {
    let fi = file_index(app, p);
    let old = app.profile.files[fi].entries[ei].value.clone();
    app.apply_edited_value(fi, ei, &old, new);
}

fn add_file(app: &mut TuiApp, p: &Path) {
    app.handle_action(Action::AddFile).unwrap();
    app.text_input.as_mut().unwrap().value = p.display().to_string();
    app.handle_action(Action::Confirm).unwrap();
}

#[test]
fn undecodable_file_added_to_config_is_never_written() {
    let h = Home::new();
    let bytes = b"# caf\xe9\nalias keep='1'\n";
    let f = h.file("latin", bytes);
    let mut app = h.app(&[]);
    add_file(&mut app, &f);
    assert!(!app.profile.files[0].writable);
    app.profile.files[0].dirty = true;
    app.handle_action(Action::Save).unwrap();
    assert_eq!(std::fs::read(&f).unwrap(), bytes);
}

#[test]
fn reload_keeps_read_only_files_read_only() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let ro = h.file("ro", "alias r=1\n");
    chmod(&ro, 0o444);
    let mut app = h.app(&[&a, &ro]);
    go_to_header(&mut app, &a);
    app.handle_action(Action::Delete).unwrap();
    app.handle_action(Action::Confirm).unwrap();
    assert_eq!(app.profile.files.len(), 1);
    assert!(!app.profile.files[0].writable);
    app.profile.files[0].dirty = true;
    app.profile.files[0].entries.clear();
    app.handle_action(Action::Save).unwrap();
    assert_eq!(read(&ro), "alias r=1\n");
}

#[test]
fn unreadable_file_is_listed_and_keeps_unsaved_edits() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let s = h.file("s", "secret\n");
    chmod(&s, 0);
    let mut app = h.app(&[&a]);
    edit(&mut app, &a, 0, "alias a=2");
    add_file(&mut app, &s);
    let fi = file_index(&app, &s);
    assert!(app.profile.files[fi].load_error.is_some());
    assert!(!app.profile.files[fi].writable);
    assert!(app.profile.files[file_index(&app, &a)].dirty);
    // The next start works with the same config
    assert!(load_shell_profile(&app.config, ShellType::Bash).is_ok());
}

#[test]
fn drop_on_group_header_respects_read_only_target() {
    let h = Home::new();
    let x = h.file("g/x", "alias x=1\n");
    let a = h.file("a", "alias a=1\n");
    chmod(&x, 0o444);
    let mut app = h.app(&[&h.td.path().join("g"), &a]);
    go_to_entry(&mut app, &a, 0);
    app.handle_action(Action::Copy).unwrap();
    app.move_state.as_mut().unwrap().insertion_cursor = 0;
    assert!(matches!(app.visible_items[0], ListItem::DirHeader(_)));
    app.handle_action(Action::Confirm).unwrap();
    assert_eq!(app.profile.files[file_index(&app, &x)].entries.len(), 1);
}

#[test]
fn delete_and_cut_check_every_selected_file() {
    let h = Home::new();
    let ro = h.file("ro", "alias r=1\n");
    let b = h.file("b", "alias b=1\n");
    chmod(&ro, 0o444);
    for action in [Action::Delete, Action::Cut] {
        let mut app = h.app(&[&ro, &b]);
        go_to_entry(&mut app, &ro, 0);
        app.handle_action(Action::ToggleSelect).unwrap();
        go_to_entry(&mut app, &b, 0);
        app.handle_action(Action::ToggleSelect).unwrap();
        app.handle_action(action).unwrap();
        assert_eq!(app.mode, AppMode::Normal);
    }
}

#[test]
fn failed_action_keeps_the_session_and_unsaved_edits() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let b = h.file("b", "alias b=1\n");
    let mut app = h.app(&[&a]);
    edit(&mut app, &a, 0, "alias a=2");
    // A regular file where the config folder should be makes saving the config fail
    app.config.source_path = a.join("config.toml");
    app.handle_action(Action::AddFile).unwrap();
    app.text_input.as_mut().unwrap().value = b.display().to_string();
    app.dispatch(Action::Confirm);
    assert!(app.message.is_some());
    assert_eq!(app.mode, AppMode::Normal);
    assert!(app.profile.files[0].dirty);
    assert_eq!(app.config.files["bash"].paths.len(), 1);
}

#[test]
fn save_leaves_no_backup_beside_the_file() {
    let h = Home::new();
    let x = h.file("rc.d/x.sh", "alias gone=1\nalias keep=1\n");
    let mut app = h.app(&[&h.td.path().join("rc.d")]);
    go_to_entry(&mut app, &x, 0);
    app.handle_action(Action::Delete).unwrap();
    app.handle_action(Action::Confirm).unwrap();
    app.handle_action(Action::Save).unwrap();
    assert_eq!(read(&x), "alias keep=1\n");
    let names: Vec<_> = std::fs::read_dir(x.parent().unwrap())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec!["x.sh"]);
}

#[test]
fn undo_after_save_is_unsaved_again_and_redo_is_not() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let mut app = h.app(&[&a]);
    edit(&mut app, &a, 0, "alias a=2");
    app.handle_action(Action::Save).unwrap();
    app.handle_action(Action::Undo).unwrap();
    assert!(
        app.profile.files[0].dirty,
        "disk still holds the saved edit"
    );
    app.handle_action(Action::Redo).unwrap();
    assert!(!app.profile.files[0].dirty, "same as on disk");
    app.handle_action(Action::Undo).unwrap();
    app.handle_action(Action::Save).unwrap();
    assert_eq!(read(&a), "alias a=1\n");
}

#[test]
fn undo_back_to_disk_content_is_clean_for_any_text_format() {
    for content in ["alias a=1\r\nalias b=2\n", "alias a=1", "alias a=1\r\n"] {
        let h = Home::new();
        let a = h.file("a", content);
        let mut app = h.app(&[&a]);
        edit(&mut app, &a, 0, "alias a=2");
        app.handle_action(Action::Undo).unwrap();
        assert!(!app.profile.files[0].dirty, "{content:?}");
    }
}

#[test]
fn undo_after_file_move_keeps_files_and_tree_matched() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let x = h.file("g/x", "alias x=1\n");
    let b = h.file("b", "alias b=1\n");
    let mut app = h.app(&[&a, &h.td.path().join("g"), &b]);
    edit(&mut app, &a, 0, "alias a=2");
    // Move a to the end, past the group
    go_to_header(&mut app, &a);
    app.handle_action(Action::StartMove).unwrap();
    let last = app.visible_items.len() - 1;
    app.file_move_state.as_mut().unwrap().insertion_cursor = last;
    app.handle_action(Action::Confirm).unwrap();
    app.handle_action(Action::Undo).unwrap();
    let crate::model::profile::TreeNode::Dir(g) = &app.profile.tree[0] else {
        panic!("group should be first");
    };
    assert_eq!(app.profile.files[g.file_indices[0]].path, x);
    let fi = file_index(&app, &a);
    assert_eq!(app.profile.files[fi].entries[0].value, "alias a=1");
    assert_eq!(app.profile.files[fi].entries[0].file_index, fi);
    assert!(!app.profile.files[fi].dirty);
}

/// Move the file `p` onto the row where the group stands, with the usual keys.
fn move_onto_group(app: &mut TuiApp, p: &Path) {
    go_to_header(app, p);
    app.handle_action(Action::StartMove).unwrap();
    let group = app
        .visible_items
        .iter()
        .position(|it| matches!(it, ListItem::DirHeader(_)))
        .unwrap();
    while let Some(at) = app.file_move_state.as_ref().map(|m| m.insertion_cursor) {
        let step = match at.cmp(&group) {
            std::cmp::Ordering::Less => Action::NavigateDown,
            std::cmp::Ordering::Greater => Action::NavigateUp,
            std::cmp::Ordering::Equal => break,
        };
        app.handle_action(step).unwrap();
    }
    app.handle_action(Action::Confirm).unwrap();
}

#[test]
fn file_moves_past_a_group() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    h.file("g/x", "alias x=1\n");
    let b = h.file("b", "alias b=1\n");
    let g = h.td.path().join("g");
    for (paths, moved, expected) in [
        (vec![&a, &g, &b], &a, vec![&g, &a, &b]),
        (vec![&a, &g, &b], &b, vec![&a, &b, &g]),
        (vec![&a, &g], &a, vec![&g, &a]),
    ] {
        let paths: Vec<&Path> = paths.into_iter().map(|p| p.as_path()).collect();
        let expected: Vec<String> = expected.iter().map(|p| p.display().to_string()).collect();
        std::fs::remove_file(h.td.path().join("cfg/config.toml")).ok();
        let mut app = h.app(&paths);
        move_onto_group(&mut app, moved);
        assert_eq!(app.config.files["bash"].paths, expected);
        assert_eq!(app.mode, AppMode::Normal);
        assert_eq!(
            app.visible_items[app.cursor],
            ListItem::FileHeader(file_index(&app, moved))
        );
    }
}

#[test]
fn one_file_and_an_empty_group_can_be_reordered() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let g = h.td.path().join("g");
    std::fs::create_dir(&g).unwrap();
    let mut app = h.app(&[&a, &g]);
    move_onto_group(&mut app, &a);
    assert_eq!(app.config.files["bash"].paths[1], a.display().to_string());
}

#[test]
fn file_moved_below_a_group_that_matches_it_joins_the_group() {
    let h = Home::new();
    let x = h.file("g/x", "alias x=1\n");
    h.file("g/y", "alias y=1\n");
    let mut app = h.app(&[&x, &h.td.path().join("g")]);
    edit(&mut app, &x, 0, "alias x=2");
    move_onto_group(&mut app, &x);
    assert_eq!(app.profile.tree.len(), 1);
    let file = &app.profile.files[file_index(&app, &x)];
    assert!(file.dirty);
    assert_eq!(file.entries[0].value, "alias x=2");
}

#[test]
fn removing_a_group_asks_in_a_popup() {
    let h = Home::new();
    let a = h.file("g/a", "alias a=1\n");
    let g = h.td.path().join("g");
    let mut app = h.app(&[&g]);
    app.cursor = 0;
    app.handle_action(Action::Delete).unwrap();
    assert_eq!(app.mode, AppMode::ConfirmRemoveGroup);
    let backend = ratatui::backend::TestBackend::new(200, 12);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal
        .draw(|f| crate::tui::ui::draw(f, &mut app))
        .unwrap();
    let title = app.messages.get("popup_title_confirm");
    assert!(terminal.backend().to_string().contains(title.trim()));
    app.handle_action(Action::Cancel).unwrap();
    assert_eq!(app.config.files["bash"].paths, [g.display().to_string()]);
    assert_eq!(app.profile.files[0].path, a);
}

#[test]
fn change_by_another_program_is_not_overwritten_by_save() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let mut app = h.app(&[&a]);
    edit(&mut app, &a, 0, "alias a=2");
    std::fs::write(&a, "alias a=1\nexport OTHER=1\n").unwrap();
    app.handle_action(Action::Save).unwrap();
    assert_eq!(read(&a), "alias a=1\nexport OTHER=1\n");
    assert!(app.profile.files[0].dirty);
}

#[test]
fn one_failing_file_does_not_stop_the_others() {
    let h = Home::new();
    let bad = h.file("bad", "alias a=1\n");
    let good = h.file("good", "alias b=1\n");
    let mut app = h.app(&[&bad, &good]);
    edit(&mut app, &bad, 0, "alias a=2");
    edit(&mut app, &good, 0, "alias b=2");
    chmod(&bad, 0o444);
    app.handle_action(Action::Save).unwrap();
    assert_eq!(read(&bad), "alias a=1\n");
    assert_eq!(read(&good), "alias b=2\n");
    assert!(app.profile.files[0].dirty);
    assert!(!app.profile.files[1].dirty);
    let msg = app.message.unwrap();
    assert!(msg.contains("bad") && msg.contains("good"), "{msg}");
}

#[test]
fn reload_that_finds_new_content_clears_undo() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let mut app = h.app(&[&a]);
    edit(&mut app, &a, 0, "alias a=2");
    app.handle_action(Action::Save).unwrap();
    std::fs::write(&a, "alias a=2\nexport OTHER=1\n").unwrap();
    app.reload_profile().unwrap();
    assert!(app.undo_stack.is_empty());
    assert!(app.message.is_some());
}

#[test]
fn overwrite_question_keeps_or_backs_up_the_disk_version() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let mut app = h.app(&[&a]);
    edit(&mut app, &a, 0, "alias a=2");
    std::fs::write(&a, "alias other=1\n").unwrap();

    app.handle_action(Action::Save).unwrap();
    assert_eq!(app.mode, AppMode::ConfirmOverwrite);
    app.handle_action(Action::Cancel).unwrap();
    assert_eq!(app.mode, AppMode::Normal);
    assert_eq!(read(&a), "alias other=1\n");
    assert!(app.profile.files[0].dirty);

    // A reload must not make wenv forget that the file changed
    app.reload_profile().unwrap();
    app.handle_action(Action::Save).unwrap();
    assert_eq!(app.mode, AppMode::ConfirmOverwrite);
    app.handle_action(Action::Confirm).unwrap();
    assert_eq!(app.mode, AppMode::Normal);
    assert_eq!(read(&a), "alias a=2\n");
    assert!(!app.profile.files[0].dirty);
    let backup =
        crate::utils::fs::backup_path(&app.config.backup_dir(), &a.canonicalize().unwrap());
    assert_eq!(read(&backup), "alias other=1\n");
}

#[test]
fn file_deleted_by_another_program_is_asked_about() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let mut app = h.app(&[&a]);
    edit(&mut app, &a, 0, "alias a=2");
    std::fs::rename(&a, h.td.path().join("moved")).unwrap();
    app.handle_action(Action::Save).unwrap();
    assert_eq!(app.mode, AppMode::ConfirmOverwrite);
    app.handle_action(Action::Confirm).unwrap();
    assert_eq!(read(&a), "alias a=2\n");
}

#[test]
fn undo_after_external_edit_cannot_erase_it() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let mut app = h.app(&[&a]);
    edit(&mut app, &a, 0, "alias a=2");
    app.handle_action(Action::Save).unwrap();
    std::fs::write(&a, "alias a=2\nexport EDITED=1\n").unwrap();
    app.reload_edited_file(0);
    app.handle_action(Action::Undo).unwrap();
    assert_eq!(app.profile.files[0].entries.len(), 2);
    edit(&mut app, &a, 0, "alias a=3");
    app.handle_action(Action::Save).unwrap();
    assert_eq!(read(&a), "alias a=3\nexport EDITED=1\n");
}

#[test]
fn removing_from_config_warns_about_unsaved_edits() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let x = h.file("g/x", "alias x=1\n");
    let mut app = h.app(&[&a, &h.td.path().join("g")]);
    for (target, header) in [(&a, 0), (&x, 2)] {
        app.cursor = header;
        app.handle_action(Action::Delete).unwrap();
        let clean = app.message.clone().unwrap();
        assert!(!clean.contains("Unsaved"), "{clean}");
        app.handle_action(Action::Cancel).unwrap();

        edit(&mut app, target, 0, "alias z=9");
        app.cursor = header;
        app.handle_action(Action::Delete).unwrap();
        let dirty = app.message.clone().unwrap();
        assert!(dirty.contains("Unsaved"), "{dirty}");
        app.handle_action(Action::Cancel).unwrap();
    }
}

/// Remove `p` from the config through the keys, which reloads the profile.
fn remove_from_config(app: &mut TuiApp, p: &Path) {
    go_to_header(app, p);
    app.handle_action(Action::Delete).unwrap();
    assert_eq!(app.mode, AppMode::ConfirmRemoveFile);
    app.handle_action(Action::Confirm).unwrap();
}

#[test]
fn reload_keeps_unsaved_edits_of_a_group_file_deleted_outside() {
    for pattern in ["g", "g/*.sh"] {
        let h = Home::new();
        let z = h.file("z", "alias z=1\n");
        let z2 = h.file("z2", "alias z=2\n");
        let x = h.file("g/x.sh", "alias x=1\n");
        let clean = h.file("g/a.sh", "alias a=1\n");
        h.file("g/y.sh", "alias y=1\n");
        let mut app = h.app(&[&z, &h.td.path().join(pattern), &z2]);
        edit(&mut app, &x, 0, "alias x=2");
        std::fs::rename(&x, h.td.path().join("moved")).unwrap();
        std::fs::rename(&clean, h.td.path().join("moved2")).unwrap();

        // A second reload must keep it too
        remove_from_config(&mut app, &z);
        remove_from_config(&mut app, &z2);

        let names: Vec<_> = app
            .visible_items
            .iter()
            .filter_map(|it| match it {
                ListItem::FileHeader(fi) => app.profile.files[*fi].path.file_name(),
                _ => None,
            })
            .collect();
        assert_eq!(names, ["x.sh", "y.sh"], "{pattern}");
        let f = &app.profile.files[file_index(&app, &x)];
        assert!(f.dirty && !f.exists);
        assert_eq!(f.entries[0].value, "alias x=2");
        assert_eq!(f.entries[0].file_index, file_index(&app, &x));

        app.handle_action(Action::Save).unwrap();
        assert_eq!(app.mode, AppMode::ConfirmOverwrite);
        app.handle_action(Action::Confirm).unwrap();
        assert_eq!(read(&x), "alias x=2\n");
    }
}

#[test]
fn reload_keeps_unsaved_edits_when_the_whole_folder_is_gone() {
    let h = Home::new();
    let z = h.file("z", "alias z=1\n");
    let x = h.file("g/x", "alias x=1\n");
    let y = h.file("g/y", "alias y=1\n");
    let g = h.td.path().join("g");
    let mut app = h.app(&[&z, &g]);
    edit(&mut app, &x, 0, "alias x=2");
    edit(&mut app, &y, 0, "alias y=2");
    std::fs::rename(&g, h.td.path().join("moved")).unwrap();
    remove_from_config(&mut app, &z);

    let paths: Vec<_> = app.profile.files.iter().map(|f| f.path.clone()).collect();
    assert_eq!(paths, [x.clone(), y.clone()]);
    assert!(matches!(&app.profile.tree[..], [TreeNode::Dir(d)] if d.file_indices == [0, 1]));
    app.handle_action(Action::Save).unwrap();
    assert!(app.profile.files.iter().all(|f| f.dirty));

    std::fs::create_dir(&g).unwrap();
    app.handle_action(Action::Save).unwrap();
    app.handle_action(Action::Confirm).unwrap();
    assert_eq!(read(&x), "alias x=2\n");
    assert_eq!(read(&y), "alias y=2\n");
}

#[test]
fn removing_a_group_drops_its_edits_even_when_the_file_is_gone() {
    let h = Home::new();
    let x = h.file("g/x", "alias x=1\n");
    let mut app = h.app(&[&h.td.path().join("g")]);
    edit(&mut app, &x, 0, "alias x=2");
    std::fs::rename(&x, h.td.path().join("moved")).unwrap();
    app.cursor = 0;
    app.handle_action(Action::Delete).unwrap();
    app.handle_action(Action::Confirm).unwrap();
    assert!(app.profile.files.is_empty());
}

/// Rewrite the config of `app` by hand, with comments, unknown keys and the paths `names`.
fn commented_config(app: &TuiApp, h: &Home, names: &[&str]) -> String {
    let mut text =
        "# mine\n[ui]\nlanguage = \"en\" # lang\n\n[files.bash]\npaths = [\n".to_string();
    for n in names {
        let p = h.td.path().join(n);
        text += &format!("  # above {n}\n  '{}', # beside {n}\n", p.display());
    }
    text += "]\n\n[other]\nkey = 1 # kept\n";
    std::fs::write(&app.config.source_path, &text).unwrap();
    text
}

/// Move the file under the cursor one place down.
fn move_file_down(app: &mut TuiApp, p: &Path) {
    go_to_header(app, p);
    app.handle_action(Action::StartMove).unwrap();
    app.handle_action(Action::NavigateDown).unwrap();
    app.handle_action(Action::Confirm).unwrap();
}

#[test]
fn config_changes_keep_comments_and_unknown_keys() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let b = h.file("b", "alias b=1\n");
    let c = h.file("c", "alias c=1\n");
    let mut app = h.app(&[&a, &b]);
    let line = |p: &Path, n: &str| format!("  '{}', # beside {n}\n", p.display());
    let text = commented_config(&app, &h, &["a", "b"]);
    let cfg = app.config.source_path.clone();

    add_file(&mut app, &c);
    let new = format!("  \"{}\",\n", c.display());
    let added = text.replace("]\n\n[other]", &format!("{new}]\n\n[other]"));
    assert_eq!(read(&cfg), added);

    remove_from_config(&mut app, &c);
    assert_eq!(read(&cfg), text);

    move_file_down(&mut app, &a);
    let (a_lines, b_lines) = (
        format!("  # above a\n{}", line(&a, "a")),
        format!("  # above b\n{}", line(&b, "b")),
    );
    let moved = text.replace(
        &format!("{a_lines}{b_lines}"),
        &format!("{b_lines}{a_lines}"),
    );
    assert_ne!(moved, text);
    assert_eq!(read(&cfg), moved);

    remove_from_config(&mut app, &a);
    assert_eq!(read(&cfg), moved.replace(&line(&a, "a"), ""));
}

#[test]
fn broken_config_on_disk_is_not_overwritten() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let x = h.file("g/x", "alias x=1\n");
    let b = h.file("b", "alias b=1\n");
    let c = h.file("c", "alias c=1\n");
    let mut app = h.app(&[&a, &b, &h.td.path().join("g")]);
    let paths = app.config.files["bash"].paths.clone();
    let cfg = app.config.source_path.clone();
    std::fs::write(&cfg, "[files.bash\n").unwrap();

    let failed = |app: &mut TuiApp, step: &str| {
        assert_eq!(read(&cfg), "[files.bash\n", "{step}");
        assert_eq!(app.config.files["bash"].paths, paths, "{step}");
        let files: Vec<_> = app.profile.files.iter().map(|f| f.path.clone()).collect();
        assert_eq!(files, [a.clone(), b.clone(), x.clone()], "{step}");
        let msg = app.message.take().unwrap_or_default();
        assert!(msg.contains("TOML parse error"), "{step}: {msg}");
        assert_eq!(app.mode, AppMode::Normal, "{step}");
    };
    remove_from_config(&mut app, &a);
    failed(&mut app, "remove");
    move_file_down(&mut app, &a);
    failed(&mut app, "reorder");
    app.cursor = app
        .visible_items
        .iter()
        .position(|it| matches!(it, ListItem::DirHeader(_)))
        .unwrap();
    app.handle_action(Action::Delete).unwrap();
    app.handle_action(Action::Confirm).unwrap();
    failed(&mut app, "remove group");
    app.handle_action(Action::AddFile).unwrap();
    app.text_input.as_mut().unwrap().value = c.display().to_string();
    let _ = app.handle_action(Action::Confirm);
    app.mode = AppMode::Normal;
    assert_eq!(read(&cfg), "[files.bash\n");
    assert_eq!(app.config.files["bash"].paths, paths);
}

#[test]
fn config_keeps_its_line_endings_and_bom() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let b = h.file("b", "alias b=1\n");
    let mut app = h.app(&[&a, &b]);
    let text = commented_config(&app, &h, &["a", "b"]);
    let cfg = app.config.source_path.clone();
    let windows = |s: &str| format!("\u{feff}{}", s.replace('\n', "\r\n"));
    std::fs::write(&cfg, windows(&text)).unwrap();
    remove_from_config(&mut app, &b);
    let line = format!("  '{}', # beside b\n", b.display());
    assert_eq!(read(&cfg), windows(&text.replace(&line, "")));
}

/// `config.toml` as another program would rewrite it.
fn write_lists(app: &TuiApp, bash: &[&Path], zsh: &[&str]) {
    let bash: Vec<String> = bash.iter().map(|p| p.display().to_string()).collect();
    let text = format!("[files.bash]\npaths = {bash:?}\n\n[files.zsh]\npaths = {zsh:?}\n");
    std::fs::write(&app.config.source_path, text).unwrap();
}

fn lists(app: &TuiApp) -> (Vec<String>, Vec<String>) {
    let mut cfg: Config = toml::from_str(&read(&app.config.source_path)).unwrap();
    let mut take = |shell: &str| {
        let list = cfg.files.remove(shell).map_or(vec![], |f| f.paths);
        list.iter()
            .map(|p| p.rsplit('/').next().unwrap().to_string())
            .collect()
    };
    (take("bash"), take("zsh"))
}

#[test]
fn paths_added_by_another_program_survive_a_config_change() {
    type Change = fn(&mut TuiApp, &Path, &Path);
    let changes: [(Change, &[&str]); 3] = [
        (
            |app, _, new| add_file(app, new),
            &["a", "other", "b", "new"],
        ),
        (|app, a, _| remove_from_config(app, a), &["other", "b"]),
        (|app, a, _| move_file_down(app, a), &["b", "a", "other"]),
    ];
    for (change, expected) in changes {
        let h = Home::new();
        let a = h.file("a", "alias a=1\n");
        let b = h.file("b", "alias b=1\n");
        let other = h.file("other", "alias o=1\n");
        let new = h.file("new", "alias n=1\n");
        let mut app = h.app(&[&a, &b]);
        // Another wenv, started for Zsh, had its list loaded too
        write_lists(&app, &[&a, &b], &["z"]);
        app.config.files.insert(
            "zsh".into(),
            FilesConfig {
                paths: vec!["z".into()],
            },
        );
        app.config.save().unwrap();

        edit(&mut app, &b, 0, "alias b=2");
        write_lists(&app, &[&a, &other, &b], &["z", "z2"]);
        change(&mut app, &a, &new);

        let zsh = vec!["z".to_string(), "z2".to_string()];
        assert_eq!(lists(&app).0, expected);
        assert_eq!(lists(&app).1, zsh, "{expected:?}");
        let shown: Vec<_> = app
            .profile
            .files
            .iter()
            .map(|f| f.path.file_name().unwrap().to_str().unwrap())
            .collect();
        assert_eq!(shown, expected);
        let fi = file_index(&app, &b);
        assert!(app.profile.files[fi].dirty, "{expected:?}");
        assert_eq!(app.profile.files[fi].entries[0].value, "alias b=2");
    }
}

#[test]
fn failed_config_save_keeps_the_list() {
    let h = Home::new();
    let a = h.file("a", "alias a=1\n");
    let b = h.file("b", "alias b=1\n");
    let mut app = h.app(&[&a, &b]);
    let before = app.config.files["bash"].paths.clone();
    let other = h.file("other", "");
    write_lists(&app, &[&a, &other, &b], &[]);
    let dir = app.config.source_path.parent().unwrap().to_path_buf();
    chmod(&dir, 0o555);
    move_file_down(&mut app, &a);
    chmod(&dir, 0o755);
    assert_eq!(app.config.files["bash"].paths, before);
    assert_eq!(lists(&app).0, ["a", "other", "b"]);

    move_file_down(&mut app, &a);
    assert_eq!(lists(&app).0, ["b", "a", "other"]);
}

/// Open or closed, for every file and group by name.
fn open_states(app: &TuiApp) -> std::collections::BTreeMap<String, bool> {
    let files = app.profile.files.iter();
    let groups = app.profile.tree.iter().filter_map(|n| match n {
        TreeNode::Dir(g) => Some((g.source_pattern.clone(), g.expanded)),
        _ => None,
    });
    files
        .map(|f| (f.path.display().to_string(), f.expanded))
        .chain(groups)
        .collect()
}

fn search_for(app: &mut TuiApp, query: &str) {
    app.handle_action(Action::Search).unwrap();
    for c in query.chars() {
        app.handle_action(Action::SearchInput(c)).unwrap();
    }
    app.handle_action(Action::Confirm).unwrap();
}

/// Files a, b and c around the group g; only a is closed.
fn app_with_open_group(h: &Home) -> (TuiApp, PathBuf) {
    let a = h.file("a", "alias qqq=1\n");
    h.file("g/x", "alias x=1\n");
    let c = h.file("c", "alias c=1\n");
    let b = h.file("b", "alias qqq=2\n");
    let mut app = h.app(&[&a, &h.td.path().join("g"), &c, &b]);
    app.profile.files[0].expanded = false;
    app.rebuild_list();
    (app, a)
}

#[test]
fn file_move_keeps_groups_and_files_open() {
    let h = Home::new();
    let (mut app, a) = app_with_open_group(&h);
    let before = open_states(&app);

    go_to_header(&mut app, &a);
    app.handle_action(Action::StartMove).unwrap();
    app.handle_action(Action::Cancel).unwrap();
    assert_eq!(open_states(&app), before, "cancelled");

    go_to_header(&mut app, &a);
    app.handle_action(Action::StartMove).unwrap();
    app.handle_action(Action::Confirm).unwrap();
    assert_eq!(open_states(&app), before, "dropped where it was");

    move_file_down(&mut app, &a);
    assert_ne!(app.profile.files[0].path, a);
    assert_eq!(open_states(&app), before, "moved");
}

#[test]
fn leaving_a_search_keeps_groups_and_files_open() {
    let h = Home::new();
    let (mut app, _) = app_with_open_group(&h);
    let before = open_states(&app);
    search_for(&mut app, "qqq");
    app.handle_action(Action::Cancel).unwrap();
    assert_eq!(open_states(&app), before);
}

#[test]
fn file_moved_during_a_search_keeps_the_results_and_open_states() {
    let h = Home::new();
    let (mut app, a) = app_with_open_group(&h);
    let before = open_states(&app);
    search_for(&mut app, "qqq");
    let results = |app: &TuiApp| -> Vec<String> {
        app.visible_items
            .iter()
            .filter_map(|it| match it {
                ListItem::Entry(fi, ei) => Some(&app.profile.files[*fi].entries[*ei]),
                _ => None,
            })
            .map(|e| format!("{}={}", e.name, e.value))
            .collect()
    };
    let found = results(&app);
    assert_eq!(found.len(), 2, "{found:?}");
    move_file_down(&mut app, &a);
    assert_ne!(app.profile.files[0].path, a);
    let mut moved = results(&app);
    moved.sort();
    assert_eq!(moved, found);
    app.handle_action(Action::Cancel).unwrap();
    assert_eq!(open_states(&app), before);
}

#[test]
fn file_move_during_a_search_steps_from_header_to_header() {
    let h = Home::new();
    let (mut app, a) = app_with_open_group(&h);
    search_for(&mut app, "alias");
    let found = app.visible_items.clone();
    assert!(found.iter().any(|it| matches!(it, ListItem::Entry(..))));

    go_to_header(&mut app, &a);
    app.handle_action(Action::StartMove).unwrap();
    assert_eq!(app.visible_items.len(), app.profile.tree.len());
    app.handle_action(Action::Cancel).unwrap();
    assert_eq!(app.visible_items, found, "cancelled");

    // One step down is the group, not the entry of a
    move_file_down(&mut app, &a);
    assert!(matches!(app.profile.tree[0], TreeNode::Dir(_)));
    assert!(matches!(app.profile.tree[1], TreeNode::File(fi) if app.profile.files[fi].path == a));
    assert_eq!(app.visible_items.len(), found.len(), "moved");
}

#[test]
fn file_move_target_stays_on_screen_and_follows_home_and_end() {
    let h = Home::new();
    let files: Vec<PathBuf> = (0..20)
        .map(|i| h.file(&format!("f{i:02}"), "alias a=1\n"))
        .collect();
    let paths: Vec<&Path> = files.iter().map(PathBuf::as_path).collect();
    let mut app = h.app(&paths);
    app.list_visible_height = 5;
    fn press(app: &mut TuiApp, action: fn() -> Action, times: usize, expected: usize) {
        for _ in 0..times {
            app.handle_action(action()).unwrap();
        }
        let at = app.file_move_state.as_ref().unwrap().insertion_cursor;
        assert_eq!(at, expected);
        // Title, column header, separator, five rows and the status line
        let backend = ratatui::backend::TestBackend::new(200, 9);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal.draw(|f| crate::tui::ui::draw(f, app)).unwrap();
        let screen = terminal.backend().to_string();
        assert!(screen.contains(&format!("/f{at:02} [")), "{at}:\n{screen}");
        // The file being moved stays marked
        assert_eq!(app.visible_items[app.cursor], ListItem::FileHeader(3));
    }
    go_to_header(&mut app, &files[3]);
    app.handle_action(Action::StartMove).unwrap();
    press(&mut app, || Action::NavigateDown, 9, 12);
    press(&mut app, || Action::NavigateUp, 9, 3);
    press(&mut app, || Action::PageDown, 4, 11);
    press(&mut app, || Action::PageUp, 4, 3);
    press(&mut app, || Action::Home, 1, 0);
    press(&mut app, || Action::End, 1, 19);
    press(&mut app, || Action::NavigateUp, 16, 3);
    // Dropped where it was: back on the file, with the entries shown again
    app.handle_action(Action::Confirm).unwrap();
    assert_eq!(app.visible_items[app.cursor], ListItem::FileHeader(3));
    assert!((app.scroll_offset..app.scroll_offset + 5).contains(&app.cursor));

    app.handle_action(Action::StartMove).unwrap();
    press(&mut app, || Action::End, 1, 19);
    app.handle_action(Action::Confirm).unwrap();
    assert_eq!(app.profile.files[19].path, files[3]);
}

#[test]
fn failed_config_save_reports_no_move() {
    let h = Home::new();
    let (mut app, a) = app_with_open_group(&h);
    let before = open_states(&app);
    let dir = app.config.source_path.parent().unwrap().to_path_buf();
    chmod(&dir, 0o555);
    move_file_down(&mut app, &a);
    chmod(&dir, 0o755);
    let message = app.message.clone().unwrap();
    let failed = app.messages.fmt("msg_failed_save_config", &[&""]);
    assert!(message.starts_with(failed.trim()), "{message}");
    assert_eq!(open_states(&app), before);
    assert_eq!(app.mode, AppMode::Normal);
    assert_eq!(app.profile.files[0].path, a);
    assert_eq!(app.visible_items[app.cursor], ListItem::FileHeader(0));
}
