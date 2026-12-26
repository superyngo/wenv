# Code audit — save/undo/reload safety, parser accuracy, install, CI
Status: Resolved (2026-12-26)

Standard-depth audit of the whole tree at `e51dd73` (v0.22.0 + docs), a follow-up to
[2026-09-29-code-audit.md](2026-09-29-code-audit.md). Open items are tracked as rows in
[../plan/BACKLOG.md](../plan/BACKLOG.md); this record is the evidence.

**Fixed 2026-12-25:** C1, H1–H8, M1–M3 (`4035333`, `be1647a`, `c987278`, `6c36b88`, `c645c2a`, `cc2171a`), M4
(`9590d44`), each repro repeated on the built program; M6 (`7447f2e`); M5
(`3402fa7`, `5066f30`). **Fixed 2026-12-26:** M7 (`5ac2733`), L1 and L2 (`d27f696`), L3, L7 and L9 (`392d36e`), L4
(`6e62dac`), L8 (`6a78139`), L6 (docs). **Declined:** L5, because it changes no behaviour and puts the parsers at risk;
revisit when a bug has to be fixed in both again. Checked by CI on Linux and Windows at `d27f696`; the macOS CI job
never started (no free runner), so macOS was checked by running the tests on a Mac (B28). The text below describes the code before those fixes.

## Executive summary

- **Health: 6 / 10.** Parsing is byte-exact and the September fixes hold at that level. The remaining
  data-loss paths are in the state around it: what wenv believes about a file (writable, dirty,
  unchanged on disk) drifts from the truth.
- **Critical 1 · High 8 · Medium 7 · Low 9.**
- **Top 3 priorities**
  1. Never write a file wenv could not read, or that is read-only (C1, H3).
  2. Tie undo and save to what is on disk (H1, H2, H4).
  3. Stop one-line `if …; fi` from swallowing the rest of the file (H7).

## Method

- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`: all pass
  (390 tests). `cargo audit`, `cargo llvm-cov`.
- Round-trip fuzz: 300,000 random line sequences per shell through `get_parser(..).parse()`, joined as
  `save_dirty_files` does. **0 mismatches, 0 panics** in Bash and PowerShell.
- TUI claims were reproduced by driving the built binary in a pseudo-terminal with a throwaway `$HOME`.
  Each finding says "reproduced" or "by reading".

Severity: 🔴 Critical · 🟠 High · 🟡 Medium · ⚪ Low. Effort is size of change: S one function,
M several functions or one module, L cross-module.

## Correctness & data integrity

### 🔴 C1 — A file wenv cannot decode is overwritten with only the new entry (reproduced)
- `load_from_disk` (`src/model/profile.rs:117`) sets `writable = false` and leaves `entries` empty, but
  `startup_file_check` (`src/main.rs:81`) then recomputes `writable` from file permissions alone.
  `add_pattern_to_config_and_profile` (`src/tui/app/profile_io.rs:56`) does the same.
- Repro: Latin-1 file `# caf\xe9 / alias keep='1' / export B=2`. The status bar says "Skipped
  (read-only)". Press `a` on it, add `alias ext=1`, `w`. On disk: `alias ext=1` and nothing else.
- Only `<name>.bak` holds the original, and the next save overwrites that. README promises such files
  are read-only.
- Fix: `writable = load_error.is_none() && check_writable(..)` in one place, and refuse to save a file
  that has `load_error`. Effort S.

### 🟠 H1 — Changes made by other programs while wenv is open are overwritten (reproduced)
- `save_dirty_files` (`src/tui/operations.rs:134`) never compares the disk with what was loaded.
- Repro: open, append `export FROM_OTHER_TOOL=1` from outside, edit another entry, `w`. The appended
  line is gone from the file and survives only in `.bak`, until the next save.
- Fix: compare current bytes with those loaded; on a difference, stop and offer reload or overwrite. Effort M.

### 🟠 H2 — Undo loses track of what is on disk (reproduced)
- `UndoSnapshot` stores the `dirty` flag of its time; saving and external edits do not update history.
- (a) Edit, `w`, `z`: the screen shows the old value, the file is not marked dirty, `w` says "No unsaved
  changes", and `q` quits silently. The undo never reaches disk.
- (b) Edit, `w`, open the file in `$EDITOR` and add a line, then `z`, edit, `w`: the added line is erased.
- Fix: derive `dirty` by comparing content with the last loaded/saved content; clear or rebase history
  after an external edit. Effort M.

### 🟠 H3 — Read-only protection has three gaps (reproduced)
- `reload_profile` (`src/tui/app/profile_io.rs:72`) never recomputes `writable`, and the default is `true`.
  After removing any file from the config, a mode-0444 file was edited and saved.
- Dropping a placement on a group header (`is_position_blocked` returns `false` for `DirHeader`,
  `src/tui/app/placement.rs`) wrote into a 0444 member file.
- Delete and cut check only the file under the cursor (`is_current_file_writable`), so a selection
  spanning files removes entries from a locked one.
- The rename in `atomic_write` succeeds on a read-only file when its folder is writable, so nothing
  stops the write later.
- Fix: one writability function used by load, reload and add; check every affected file; make
  `save_dirty_files` refuse non-writable files. Effort M.

### 🟠 H4 — Undo after a file move puts files under the wrong group (reproduced)
- `restore_snapshot` restores `files` in the old order but not `tree`, whose indices follow the new order.
- Repro: config `~/a, ~/g, ~/b`; edit `a`, move `a` below `b`, `z`. The group `~/g` now shows `~/a` and
  `~/g/x`. Pressing `d` on `~/a` offers "Move file 'a' to trash?" instead of removing it from config.
- Fix: store the tree in the snapshot, or clear history when the order changes. Effort S.

### 🟠 H5 — `.bak` files in a sourced directory bring deleted settings back (reproduced)
- `atomic_write` puts `<name>.bak` beside the file. For a directory such as `~/.bashrc.d`, a
  `for f in ~/rc.d/*; do . $f; done` loop loads the backup as well.
- Repro: delete `alias gone` from `rc.d/x.sh` and save; a new bash still defines `gone`. The backup also
  shows up in wenv as a second file.
- Fix: keep backups in wenv's own config directory (owner's decision, 2026-12-25), not beside the
  original file. Effort S.

### 🟠 H6 — One unreadable file ends the program, loses edits and blocks restart (reproduced)
- `append_resolved_pattern` returns the read error with `?` (`src/model/profile.rs:389`, `:414`); from the TUI it
  leaves the event loop.
- Repro: with an unsaved edit, press `n` and add a mode-000 file. wenv exits with code 1 and the edit is
  lost. The path was already saved to `config.toml`, so every later start fails until it is edited by hand.
- Fix: treat a read error like a decode error (`load_error`); never let an action error end the session
  with unsaved edits. Effort S.

### 🟡 M1 — Panic at startup after "Remove this path from config" (reproduced)
- `startup_file_check` (`src/main.rs:77`) filters `profile.files` but not `profile.tree`:
  `index out of bounds: the len is 1 but the index is 1` at `src/model/profile.rs:198`.
- The config is saved first, so the next start works. Fix: reload the profile instead. Effort S.

### 🟡 M2 — Removing a file or group from config drops unsaved edits without a warning (reproduced)
- The trash prompt mentions unsaved edits; `ConfirmRemoveFile` and `ConfirmRemoveGroup` do not, and `q`
  then quits silently. Effort S.

### 🟡 M3 — Saving stops at the first file that fails (reproduced)
- The `?` in `save_dirty_files` skips every later file. A locked first file kept `~/b` from being saved.
  Fix: try all files and report the failures. Effort S.

### 🟡 M4 — Any config change made in the TUI deletes comments in `config.toml` (reproduced)
- `Config::save` re-serializes the struct. Fix: edit in place with `toml_edit`. Effort M.

## Parser accuracy

Files still round-trip exactly, but entries are cut in the wrong place, so deleting, moving or
commenting one acts on the wrong lines.

### 🟠 H7 — A one-line `if …; fi` or `for …; done` swallows what follows (reproduced)
- `src/parser/bash/mod.rs` and `src/parser/pwsh/mod.rs`: `saturating_sub(count_control_end)` runs before adding
  `count_control_start`, so a balanced line leaves depth 1 instead of 0.
- Repro: `if [ -f ~/.x ]; then . ~/.x; fi` followed by aliases, exports and another `if` block became
  one Code entry `L1-L9`. This idiom is in many default rc files; Zsh uses the same parser.
- PowerShell too: `if (Test-Path x) { . x }` followed by `Set-Alias a b` became one Code entry.
- Fix: compute the net per line in both parsers. Effort S.

### 🟡 M5 — Other wrong splits (reproduced)
- `# all done` inside an `if` ends the block early; `# note; if you like` starts one.
- Heredoc bodies and multi-line double-quoted values are parsed as aliases and exports.
- `my-fn() {` is not recognized (`\w+`), and its body is split into entries.
- Fix: skip comments when counting keywords; track heredocs and double quotes; widen the name pattern. Effort M.

## Security & supply chain

- No vulnerabilities from `cargo audit`. No shell injection or `unsafe` in production code.
- ⚪ L1 — Three warnings: `chrono 0.4.45` unmaintained (RUSTSEC-2026-0543), `rustix 1.1.3` unsound xattr
  functions (RUSTSEC-2026-0486, via `crossterm`/`tempfile`), `pin-project-lite 0.2.17` yanked.
  `cargo update` should cover the last two. Effort S.
- ⚪ L2 — `release.yml` inserts the manual `tag` input directly into a shell script in the publish job,
  which has `contents: write`. Only people with write access can trigger it. Use `env:`. Effort S.
- ⚪ L3 — `atomic_write` does not keep the file's owner, so running with `sudo` can leave a user's rc file
  owned by root (by reading). Effort S.

## Install, CI & tests

### 🟠 H8 — Documented install methods give a program that does not start, or do not exist (reproduced)
- README offers `cargo install wenv`, but crates.io has no crate `wenv` (checked 2026-12-25).
- `cargo build --release` gives a binary that exits 1 with "Required snippets resource … not found"
  unless another install already supplies `Resources/`.
- Fix: embed the default snippets with `include_str!`, as i18n does, and keep the file as an override;
  correct the README. Effort S.

### 🟡 M6 — Checks run only when a release tag is pushed
- `release.yml` is the only workflow. v0.22.0 took four runs, three failed in the check job (tests twice, clippy once) after tagging.
- Fix: a push/PR workflow with fmt, clippy and tests, ideally also on Windows and macOS. Effort S.

### 🟡 M7 — The riskiest code is the least tested
- Line coverage 71.6% overall; parsers 91–100%. `navigation.rs` 15%, `external.rs` 23%, `main.rs` 26%,
  `confirm.rs` 31%, `placement.rs` 53%, `profile_io.rs` 62%. Every reproduced state bug is in these files.
- Fix: scenario tests through `TuiApp` for each repro above, written with its fix. Effort M.

## Performance

No hotspot at rc-file scale. `$PROFILE` starts `pwsh` on every path resolution, because the cache
built for it is unused (L4).

## Architecture & maintainability

- ⚪ L4 — Unused code: `config/cache.rs` (ARCHITECTURE.md describes it as active), `formatter/` (only
  re-exported), `is_dir_writable`, `extract_function_body`. Effort S.
- ⚪ L5 — `BashParser::parse` (378 lines) and `PowerShellParser::parse` (458 lines) still share a loop
  shape, so H7 exists twice; `action_confirm` is 255 lines. Effort L.
- ⚪ L6 — Docs that do not match the code: README `--shell powershell` (rejected; only `pwsh`),
  `cargo test --test integration` (no such target), snippet picker key `n` (it is `a`);
  development.md on `thiserror`; CONTEXT.md says all of `docs/tmp/` is ignored. Effort S.
- ⚪ L7 — UTF-16 files in a directory or glob group are hidden, because `is_likely_text` rejects NUL bytes
  (by reading). Effort S.
- ⚪ L8 — A file cannot be moved past a group: the group header is not a valid target, and the result is
  "No change" (reproduced). The group-removal prompt appears only in the status bar, without the popup
  other prompts use (reproduced). Effort S.
- ⚪ L9 — `expand_env_vars` replaces by text, so `$A` also changes `$AB` in the same path; `tilde_collapse`
  matches `/home/wenx` for home `/home/wen` (by reading). Effort S.

Already tracked: B1 (stale parser docs), B3 (`LICENSE`), B5 (`rust_out`). B4 is partly answered:
`tests/roundtrip_tests.rs` covers the round-trip check.

## Action plan

1. **Data safety**: C1, H3, H6, M1, M2, M3, then H1, H2, H4, H5; each with its scenario test (M7).
2. **Accuracy and first run**: H7, H8, M6.
3. **Later**: M4, M5, L1–L9; L5 only after the scenario tests exist.

## Metrics

| Metric | Value |
|---|---|
| Rust files | 55 in `src/`, 12 in `tests/` |
| Lines | 15,554 `src/` (including unit tests), 1,404 `tests/` |
| Tests | 390 passing (2 doctests), 0 failing, 16 ignored doctests |
| Coverage | 71.6% lines, 72.4% regions |
| Functions over 120 lines | 7 |
