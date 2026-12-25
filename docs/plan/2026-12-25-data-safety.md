# Data safety: load, save, undo and reload
Status: In progress (approved by the owner 2026-12-25)

Closes backlog B7–B12 and B15; adds part of B19. Findings: [audit](../audit/2026-12-25-code-audit.md)
C1, H1–H6, M1–M3.

## Decisions
- Backups live in wenv's own config folder (owner, 2026-12-25).

## Approved behaviour
- **Backup path**: `~/.config/wenv/backups/<full path of the file>.bak`, one per file, folders mode 0700.
  `config.toml` uses the same rule. A failed backup still stops that save. Existing `.bak` files are left alone.
- **File changed on disk since loading (H1)**: that file is not saved; wenv asks whether to overwrite it.
  Yes: the disk version goes to the backup, then wenv's version is written. No: edits stay unsaved.
- **External edit, or a reload that finds changed content (H2)**: undo history is cleared, with a message.

## Commits

### 1. One rule for "may be written", and unreadable files (C1, H3, H6)
- `src/model/profile.rs`: a read error sets `load_error` like a decode error; `refresh_writable()` is the
  only place that sets `writable` (exists, no `load_error`, permission check).
- `src/main.rs`, `src/tui/app/profile_io.rs`: use it at startup, add and reload. `reload_profile` loads the
  new profile before dropping the old one, so a failure keeps unsaved edits.
- `src/tui/app/placement.rs`: a group header is blocked when its drop target is not writable; cut checks
  every selected file. `profile_io.rs`: delete does the same.
- `src/tui/operations.rs`: save refuses a file that is not writable.
- `src/tui/app/mod.rs`: an action error becomes a status message instead of ending the session.

### 2. Backups in the config folder (H5)
- `src/utils/fs.rs`: `backup_path` returns the new location; `atomic_write` creates its folders.
- `README.md`, `docs/reference/ARCHITECTURE.md`, `src/lib.rs`: describe it.

### 3. Save and undo follow the disk (H1, H2, H4, M3)
- `src/model/profile.rs`: keep the bytes last read or written.
- `src/tui/operations.rs`: save compares them with the disk, continues past a failing file, and reports
  saved, failed and changed files. Undo matches files by path, keeps the current order and tree, and works
  out `dirty` by comparing with the stored bytes.
- `src/tui/app/external.rs`, `profile_io.rs`: clear history as described above; reload keeps the stored
  bytes of files with unsaved edits, so a later save still notices an outside change.
- `src/tui/state.rs`, `src/tui/app/{mod,confirm}.rs`, and the key and prompt handling: overwrite question.
- `assets/i18n/en.toml`, `languages/zh-TW.toml`: new messages.

### 4. Startup panic and unsaved-edit warnings (M1, M2)
- `src/main.rs`: reload the profile after removing a path from config.
- `src/tui/app/profile_io.rs`: the remove-file and remove-group questions say when unsaved edits will be lost.

## Checks
- Each finding gets a test that fails before its fix, through `TuiApp` where the bug is in the interface.
- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` before every commit.
- At the end, repeat the audit's scenarios on the built program and compare the files on disk.

## Not included
Parser bugs, `config.toml` comments, snippets and CI (B13, B14, B16–B18, B20).
