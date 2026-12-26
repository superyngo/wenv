# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### 2026-12-26

- docs: update to repo-guides 5.6.1 (instructions v9): facts about the host or another repo are found through the host index
- docs: the three lessons in `docs/note/` are absorbed by the skills repo
- docs: close backlog row B6; the v0.22.1 release page shows the tag's notes

## [v0.22.1] - 2026-12-26

### 2026-12-26

- fix: Bash and Zsh aliases on one line with `\"` or `'\''` in their value are listed as aliases (B24)
- fix: a top-level `{ … }` block in Bash and Zsh files is one entry; aliases and exports inside it are no longer listed one by one, as in an `if` block (B25)
- fix: `$A/$AB` in a config path expands each variable on its own, and a folder such as `/home/wenx` is no longer shown as `~x` (audit L9)
- fix: UTF-16 files in a folder or glob group are listed (audit L7)
- fix: saving keeps the owner and group of the file on Linux and macOS, for example under `sudo` (audit L3)
- fix: a file can be moved past a group (`m`), also when it is the only file, and the group is marked as the target (audit L8)
- fix: removing a group from the config asks in the same popup as the other prompts (audit L8)
- test: the startup prompts for missing files are covered by tests; their code moved from `src/main.rs` to `src/cli/startup.rs` (audit M7, B19)
- refactor: remove unused code: the `cache.toml` module, the `formatter` module and two helpers; an existing `cache.toml` is left alone (audit L4)
- perf: PowerShell is started once per run to resolve `$PROFILE`, not for every lookup (audit L4)
- chore: update `trash`, `rustix` and `pin-project-lite`; `cargo audit` reports no warnings and `chrono` is gone (audit L1)
- ci: the release job passes the tag to its script through the environment instead of pasting it into the script (audit L2)
- docs: correct the `--shell` and test commands in the README, `thiserror` in development.md and the scratch folder in CONTEXT.md (audit L6)
- docs: close backlog rows B19, B20, B24 and B25, the plan for the remaining audit items and the 2026-12-25 audit; decline audit L5; add B27
- ci: pause the macOS job, because GitHub had no free runners (B28)
- fix: open groups stay open after moving a file, cancelling the move or leaving a search (B26)
- fix: moving a file during a search keeps the matching entries in the list (B26)
- fix: when the config cannot be saved, moving a file reports only the failure, no longer "File moved" (B26)
- fix: moving a file (`m`) during a search steps from one file or group to the next, no longer onto entries (B29)
- fix: while a file is moved (`m`), the list scrolls with the target, and Home and End pick the first and last row (B30)
- fix: when a file move ends without a change, the cursor returns to that file (B30)
- docs: add the `LICENSE` file (MIT) that the README links to (B3)
- refactor: remove the unused `ShellType::default_config_path` (B27)
- docs: rewrite PENDING_STATE_MACHINE.md in English against the current parsers, and correct the module docs in `src/parser` (B1)
- docs: check PARSER_FLOW.md against the parsers and add PowerShell; ENTRY_MODEL.md no longer says that unknown lines are skipped or that blank lines above an entry join it (B2)
- fix: a multi-line `name=( … )` in Bash, such as `plugins=(`, is named after all its lines; blank lines and code after `)` were left out of the name (B32)
- refactor: remove parser code that only its own tests used: `QuotedValueBuilder`, `CommentBlockBuilder` (now the function `is_standalone_comment`), `Entry::merge_trailing`, unused `PendingBlock` methods and `BoundaryType::Complete` (B31)
- test: `tests/roundtrip_tests.rs` covers every input of the round-trip audit probe; the audit report names the test instead of a scratch folder (B4)
- chore: remove the compiled binary `rust_out` from git (B5)
- docs: add `docs/note/` with three lessons that hold beyond this repo, on undo after a save, backups and checking a parser

### 2026-12-25

- docs: re-pin to repo-guides 5.4.0 (instructions v8): the `conduct.approve-change` pin exempts the in-repo records `conduct.record-now` requires; no new MUST, no hunk skipped
- docs: record the 2026-12-25 code audit (1 critical, 8 high, 7 medium, 9 low) and add backlog rows B7–B20
- fix: never write files that are read-only, unreadable or not valid text; an unreadable file or a failed action no longer ends the session (audit C1, H3, H6)
- fix: keep backups in `~/.config/wenv/backups/` instead of beside the file, where a shell could load them; existing `.bak` files are left in place (audit H5)
- fix: ask before overwriting a file another program changed; undo after a save counts as unsaved, and undo no longer misplaces files or erases external edits; one failed save does not stop the others (audit H1, H2, H4, M3)
- fix: no crash after removing a missing file from the config at startup; removing a file or group from the config warns about unsaved edits (audit M1, M2)
- docs: close backlog rows B7–B12 and B15 and the data safety plan
- fix: a control block on one line (`if …; then …; fi`, PowerShell `if (…) { … }`) no longer swallows the entries below it; keywords in comments, quotes and arguments no longer open or close a block (audit H7)
- fix: default snippets are built into the program, so wenv starts without a `Resources/` folder; a `snippets.toml` found in the search locations still replaces them, and a broken one is named in the error (audit H8)
- ci: run formatting, clippy and tests on Linux, macOS and Windows on every push and pull request (audit M6)
- docs: close backlog rows B13, B14 and B18 and the accuracy and first run plan
- fix: a file in a folder or glob group that another program deletes stays in wenv while it has unsaved edits; saving asks before writing it again (B21)
- fix: a comment followed by plain code is an entry of its own and no longer joins the alias, export, source, function or array below it (B22)
- fix: adding, removing or reordering files changes only the path lists in `config.toml`; comments, layout, unknown keys, line endings and BOM stay, and a file that cannot be parsed is no longer overwritten (audit M4)
- docs: close backlog rows B16, B21 and B22 and the plan for keeping the user's text
- fix: heredocs, quoted text and `\` continuations over several lines stay in one entry in Bash and Zsh files; what is inside them no longer shows up as entries or ends the function or block around it (audit M5)
- fix: Bash and Zsh functions with `-`, `.`, `:`, `+` or `@` in their name, or a body in parentheses, are one function entry (audit M5)
- fix: changing the file list in wenv keeps paths another program added to `config.toml` in the meantime, and no longer resets the lists of other shells (B23)
- docs: close backlog rows B17 and B23 and the plan for joined lines and the shared config

### 2026-12-23

- fix: show the tag's notes on the GitHub Release page instead of the commit message (B6)

### 2026-12-17

- docs: re-pin to repo-guides 5.2.0 (5.1.2 nest-only, 5.1.3 work-only, 5.2.0 new SHOULDs conduct.sync-on-touch/conduct.backup-ledger — none apply here, no new MUST, no template change)

### 2026-12-16

- docs: re-pin to repo-guides 5.1.1 (5.1.0 new SHOULDs docs.backlog-archive/docs.changelog-window/docs.summary-line; 5.1.1 procedure wording fix): no new MUST, instructions stays v7; thresholds: no BACKLOG, releases cut so changelog-window n/a

### 2026-12-11

- docs: re-pin to repo-guides 5.0.0 (instructions v7; 5.0.0 changes only the work profile): CONTEXT gains `VCS: git`. Skipped instructions v7 hunks: H1 (work MUST rules in the precedence line), H2/H3 (`VCS: none` readings)

### 2026-12-10

- docs: adopt repo-guides 4.0.0, replacing the frozen repo-docs: `CONTEXT.md` carries `Guide: repo-guides 4.0.0`; `AGENTS.md` is the template-v6 instruction index (pins every MUST conduct rule of the `dev` profile: `conduct.*`, `dev.plan-before-code`, `dev.bugfix-report`; workflow steps that restate pinned or profile rules are dropped; the change checks and the read-before-parser rule stay as `## This repo` lines); build/lint/test commands, code style and testing conventions moved from `AGENTS.md` to `docs/reference/development.md` (indexed in `docs/reference/README.md`); no `Overrides:` lines and no new ADRs; `CLAUDE.md` is `@AGENTS.md`.

### 2026-12-09

- docs: agent instruction file is `AGENTS.md`; `CLAUDE.md` is the single line `@AGENTS.md` (repo-guides `docs.instruction-file`, wensdev T11); the old link-only `CLAUDE.md` was not loaded by Claude Code

### 2026-11-20

- docs: repo-docs wave B — `plan/BACKLOG.md` reshaped to the living-backlog template (IDs, Pending verification / Awaiting external / Watching; B1 widened to stale `//!` docs; B4 audit-probe and B5 `rust_out` decisions added); `AGENTS.md` architecture tree and `value` rules replaced by links to `ARCHITECTURE.md`/`ENTRY_MODEL.md` (stack moved to `ARCHITECTURE.md`); README key-binding table replaced by a glossary-term summary linking `KEYMAP.md`; `.gitignore` narrows `docs/tmp/` to `docs/tmp/*-scratch/`.
- docs: `docs/tmp/` sweep — trashed `claude-scratch/audit-probe/target` (692MB gitignored Cargo build output, no documentary value); archived 75 loose pipeline-log files (spec-review/plan-verify/implement/spec-compliance/code-review rounds for the 2026-05-22 multi-layer-tree-and-config-fallback-design spec) to `docs/tmp/archive/2026-11.tar.gz` and trashed the originals.

### 2026-11-19

- docs: align with repo-docs rules — `Profile: dev` in `CONTEXT.md`; `Status:` moved to line 2 in `plan/BACKLOG.md` and `audit/2026-09-29-code-audit.md`; `plan/README.md` lists `BACKLOG.md` under `## In progress` as `In progress` (was `Living`) with the template backlog line; folder indexes get a `## Landed` heading above the table.

## [v0.22.0] - 2026-09-29

- test(ci): `edit_file_refuses_when_dirty` no longer builds a `CrosstermBackend<Stdout>` terminal (crossterm's `size()` fails on CI's non-TTY stdout); `run_edit_file`/`suspend_tui`/`resume_tui` are now generic over `ratatui::backend::Backend` and the test uses `TestBackend`.

- fix(parser): unclosed function/block at EOF is kept as a `Code` entry instead of being dropped (saving no longer deletes those lines); `strip_quotes` no longer panics on a lone quote (`export FOO="`, `source '`, `$env:X = "`); alias/export/source entries keep their original indentation; PowerShell no longer uses `.lines()` (audit C1, C2, H1).
- fix(io): rc files keep their encoding on save — UTF-8/UTF-16 BOM, CRLF and missing final newline are replayed (new `utils::text::TextFormat`); non-UTF-8 files are shown read-only with a named warning instead of aborting startup (audit H2, H4, L1, L2).
- fix(io): rc files and `config.toml` are written via temp file + rename, follow symlinks, keep permissions and leave a `<name>.bak` (new `utils::fs::atomic_write`) (audit C4).
- fix(tui): panic hook restores raw mode / alternate screen before the panic message prints (audit C3).
- fix(cli): `$EDITOR` values with arguments (`code --wait`) work; non-TTY runs of `wenv .` and the missing-file prompt no longer fail with raw I/O errors (audit M3, M4).
- fix(tui): file move reorders `config.toml` by pattern (not by resolved-file index) and rebuilds the tree; moves inside a glob/dir group are refused with a message (audit H5).
- fix(tui): cancelling delete no longer clears redo or evicts undo (snapshot pushed on confirm); reload clears both stacks when the file set changes; editing a file externally with unsaved changes is refused (audit H3, H6).
- fix(ui): entry-detail/confirm titles and "nothing to undo" come from the i18n catalog; search highlights use char counts (not bytes) and the NAME column pads by display width so CJK names align (audit M7).
- feat(i18n): translations overlay English per key (a missing key no longer fails the whole file), `zh-TW` is embedded in the binary, and `--lang <code>` / `--no-color` set the language/colors for one run (audit M5, L5). 
- feat(tui): text inputs (filter, path prompt, inline edit) gain `Ctrl+A/E`, `Ctrl+U/K/W/Y` (kill/yank), `Alt+B/F`/`Ctrl+←/→` word motion and `Ctrl+Z` per-field undo; other Ctrl/Alt chords no longer insert text (audit M6).
- fix(tui): after a cut-drop the cursor lands on the moved entry (audit M1); trash prompt warns about unsaved edits and failure says the file was left in place (audit M2).
- chore(deps): upgrade `ratatui` 0.30 / `crossterm` 0.29 (clears `lru`/`paste` advisories), bump `anyhow`, drop unused `time`, `colored`, `terminal_size`, `thiserror` (clears RUSTSEC-2026-0009); `cargo audit` is now clean (audit H8, L3).
- perf: `$VAR`/`%VAR%` regexes compiled once (audit L4).
- refactor: removed dead `cut_entries`/`paste_entries`, `utils::path::{read_file, write_file, check_file_readable, normalize_path, expand_tilde}` and their tests; corrected crate docs (audit T2, L8).
- test: replaced the never-compiled `tests/integration/` with `tests/cli.rs` smoke tests (audit T1).
- ci: release workflow gets a `check` job (tag = `Cargo.toml` = `CHANGELOG.md` version, fmt, clippy, tests) required before builds, read-only default token with `contents: write` only on the release job, and a pinned `cross` (audit H7).
- refactor: Bash and PowerShell parsers share pending-block, blank/comment/code handling (`PendingBlock::into_comment_or_code_entry`, `flush_pending`, …; −347 lines) (audit L7); `tui/app.rs` split into `tui/app/{mod,confirm,navigation,placement,text_input,external,profile_io}.rs` and `handle_action` reduced from ~1,200 to ~190 lines (audit L6).
- feat(i18n): every user-visible TUI string now comes from the message catalog (map-based `Messages::get`, 153 keys in `assets/i18n/en.toml`, complete `zh-TW` translation, tests for key-set/placeholder parity); English output unchanged (audit M5).
- fix(ui): Help/Detail popups no longer panic on terminals shorter than 3 rows or 0 columns wide (found while verifying on the real binary under a pty); regression test renders every popup at tiny sizes.
- test: byte-exact round-trip table tests for both shells (`tests/roundtrip_tests.rs`) (audit T3).

- docs: reorganize documentation into `docs/{reference,adr,spec,plan,debug,audit}` with folder indexes; `CONTEXT.md` is now the entry index and the glossary moved to `docs/reference/glossary.md`. Specs/plans moved out of `docs/superpowers/` and `.opencode/plans/`, given `Status:` lines, and spec filenames paired with plans. Stale `ENTRY_MODEL`/`PARSE_FORMAT_FLOW` docs archived as superseded specs; new English `ARCHITECTURE`, `ENTRY_MODEL`, `KEYMAP` references (keymap now lists `y` redo). `CLAUDE.md` slimmed to a pointer to `AGENTS.md`. Added ADR 0002 recording the v0.17 reversal of ADR 0001's config fallback chain, and `docs/plan/BACKLOG.md`.

## [v0.21.0] - 2026-07-18

### Added
- 2026-07-18 — Text inputs now honor the baseline editing contract: the file-path prompt gains `Home`/`End`/`Del` and the filter input gains full caret editing (`←/→/Home/End/Backspace/Del`) with a visible block caret; both are multibyte-safe (char-indexed, previously byte-indexed — non-ASCII input could panic).
- 2026-07-18 — Help popup is scrollable (`↑↓`/`PgUp`/`PgDn`/`Home`/`End`) and includes an About section (description, version, author, license, repository — single-sourced from `Cargo.toml`).
- 2026-07-18 — `NO_COLOR` is honored: the TUI degrades to monochrome, mapping colored focus/selection backgrounds to reverse-video so the cursor stays findable.
- 2026-07-18 — File-path prompt scrolls horizontally when the value overflows the field (caret stays visible).
- 2026-07-18 — Help/About popup now includes a Privacy statement (wenv is fully offline — no network, no telemetry).

### Fixed
- 2026-07-18 — Off-by-one in the list viewport height (chrome undercounted the column header + separator as one row): with the cursor at the bottom, the first `↑` scrolled the viewport while the cursor stayed put. Regression-tested against a render buffer.
- 2026-07-18 — Popup sizing no longer underflows on very small terminals (`saturating_sub`), and popup widths are computed from display width (CJK-safe) instead of byte length.

## [v0.20.0] - 2026-06-23

### Added
- 2026-06-23 — `Delete` key now works as an alias for `d` (delete entries / remove file / remove group) in normal and filter-active modes.
- 2026-06-23 — Pressing `a` on a directory-group header now prompts for a new file name, creates the file in the group's directory, and opens it in `$EDITOR`. If the group is a glob, a name that won't match the pattern is still created but flagged (it won't rejoin the group on reload). File headers (grouped or not) keep the add-entry flow.

### Changed
- 2026-06-23 — Pressing `d`/`Delete` on a file **inside a directory group** now moves the actual file to the system trash (with a `y/n` confirm) instead of attempting a config removal — a grouped file isn't its own config entry. Standalone file headers still remove the pattern from config (file untouched).

### Fixed
- 2026-06-23 — PowerShell source entries now derive their display name from both `/` and `\` path separators, so Windows-style paths like `.\aliases.ps1` resolve to `aliases` on any host (previously mis-stemmed to `.\aliases` on Unix).

## [v0.19.2] - 2026-06-08

### Added
- PowerShell parser now recognises **typed scriptblock assignments** such as `$var = [SomeType] { ... }` and `$var = [Some.Type] { param($m) }`. Previously only plain `$var = {` was detected; the typed form was parsed as raw code.

### Fixed
- `test_try_parse_source` expectation corrected (`file_stem` returns `aliases`, not `.\\aliases`).
- `test_normalize_absolute_path` marked `#[cfg(unix)]` so it no longer fails on Windows builds.

## [v0.19.1] - 2026-06-08

### Added
- 2026-06-08 — `Home` and `End` keys now work in copy/cut placement mode (`c`/`x`), jumping the green target box to the top or bottom of the list. Previously both keys were no-ops while placing.

## [v0.19.0] - 2026-06-08

### Changed
- 2026-06-08 — While in copy/cut placement, pressing `c` or `x` now switches the pending operation between copy and move without leaving the mode (the status bar shows `Copy:`/`Move:`). Switching to move is rejected when a source file is read-only.
- 2026-06-08 — Reworked copy/cut into a shared move-style **placement** flow and remapped keys. `c` (copy) and `x` (cut) now mark the source entries **blue** and enter a placement mode where `↑↓` steers a **green** target box; `v` or `Enter` drops, `Esc` cancels. Copy inserts clones (sources kept); cut drops then removes the sources (net move). Sources stay visible until the drop — only the post-drop behavior differs. The standalone clipboard/`v`-paste-anywhere flow is removed (paste happens inside placement); the entry-level `m` move mode is removed (`m` now reorders **files** only). Key swap: **`a`** = insert entry (snippet menu + $EDITOR, was `n`), **`n`** = new file path (add to config, was `a`). The list now scrolls to follow the green target.

### Added
- 2026-06-08 — Inline editor for single-line entries. Pressing `e` on an entry whose raw value occupies a single line now edits it **in-place** (block cursor, `←/→/Home/End` + `Backspace/Del`, horizontal overflow scrolling, and a status-bar position hint showing the caret column and overflow window `col {caret}/{len}  ⟨start–end⟩`) instead of launching `$EDITOR`. Multi-line entries (merged comments / combined values) still open `$EDITOR`. New `E` key forces the external editor for any entry. Commit re-parses through the same path as the external editor, so name/type are re-derived and behavior is identical apart from being inline. Editor mechanics ported from the sibling `confy` project.

### Fixed
- 2026-06-08 — The filter (`/`) now hides non-matching entries that live inside a matched file. Previously, once any entry in a file matched the query, every entry in that file was shown — so non-matching entries in the same file/group still appeared. `build_visible_list_filtered` now filters at the entry level using the matched `(file, entry)` set, not just at the file level.

## [v0.18.2] - 2026-06-04

### Changed
- The `a` (add path) action now accepts every format the config file supports — plain files, `~`, `$VAR`/`%VAR%` variables, glob patterns (`*`/`?`), and directories — instead of single concrete files only. Globs and directories load as a file group; a single non-existent file still offers the create prompt. The add flow now reuses the same pattern-resolution path as the initial config load (`append_resolved_pattern`), so both behave identically.

## [v0.18.1] - 2026-06-04

### Fixed
- Functions containing a `${#arr}` parameter-length expansion (or `$#`) no longer fail to parse. The `#` inside `${#...}` was misread as a comment start by the brace/paren counters, so the closing brace went uncounted and the function body never closed ("Unclosed function definition"), swallowing all following entries. `#` is now only treated as a comment at a word boundary (start of line or after whitespace).

## [v0.18.0] - 2026-06-03

### Changed
- The `a` (add file path) action now opens a centered popup input window instead of an inline bottom bar.

### Fixed
- Adding a file path (`a`) now immediately shows the new file and its entries in the tree. Previously the file was added to `profile.files` but no matching tree node was created, so it stayed hidden until reload.
- Removing a file path (`d`) no longer panics with an index-out-of-bounds in `build_visible_list`. The removal now rebuilds the profile via `reload_profile()`, keeping `profile.files` and `profile.tree` in sync (the old in-place `retain` left stale file indices in the tree) while preserving unsaved (dirty) changes.
- Path-resolver warnings (e.g. `⚠ Skipping config path (unresolved variables)`) no longer corrupt the TUI display. They are suppressed while the alternate screen is active (`set_quiet`), so a stray warning written during reload can no longer scroll/duplicate the rendered list. Warnings still print normally for CLI/startup before the TUI opens.
- Windows CRLF config files no longer cause screen tearing in the TUI list. Carriage returns and other control characters are now escaped/stripped when rendering the value and name columns and the detail popup, so a stray `\r` can no longer move the terminal cursor mid-row. The stored value keeps its raw line endings (files save unchanged).

## [v0.17.0] - 2026-05-25

### Breaking changes
- Config (UI + file lists) lives at a single fixed location `~/.config/wenv/config.toml` again, created from a template when missing. The multi-location fallback chain and the `WENV_CONFIG_DIR` env var are removed; use the new `-c/--config <PATH>` flag for an alternate location.
- Snippets are split out of `config.toml` into a separate **mandatory bundled resource** `Resources/snippets.toml`. It is never auto-generated; if it cannot be found in the search chain the app prints the searched paths and exits non-zero. The embedded default snippets are removed.
- TUI startup default: all groups and files start collapsed; press `9` to expand all or `0` to collapse all.

### Added
- Three-layer TUI tree: group → file → entry. Globs (`~/.zshrc.d/*`), directory paths, and variables that resolve to directories produce a group.
- `wenv config` subcommand opens the active config in `$EDITOR`.
- `-c, --config <PATH>` global flag to use an alternate `config.toml` location.
- Release tarballs bundle the whole `Resources/` directory (snippets) next to the binary.
- Sibling `cache.toml` for PowerShell `$PROFILE` resolution (lazy invalidation).
- Variable-bearing paths display as `<resolved> (<original-pattern>)`.

### Fixed
- Expanding a directory group no longer force-opens every file inside it. Toggling a group now reveals only its file headers (level 2); each file keeps its own expanded state, so startup and `0` (collapse all) leave all three levels collapsed.

## [v0.16.0] - 2026-04-24

### ✨ NEW FEATURES

- **Filter mode** replaces the previous fuzzy search. Press `/` to open the filter input bar; entries not matching the query are removed from the list in real time. Press `Enter` to commit and enter `FilterActive` mode where normal navigation and all entry operations work on the filtered list. Press `Esc` (from either filter stage) to clear the filter and restore the full list. Keyword characters are highlighted in all visible entries; the old match/selected-match background highlights are removed.

## [v0.15.1] - 2026-03-31

### 🐛 FIXED

- Fix PowerShell parser failing when `<# ... #>` block comments inside functions/classes/scriptblocks contain `{` or `}` braces. Block comment depth is now tracked within `BraceCounting` blocks so braces inside comments are correctly ignored.
- Fix move-down off-by-one error: moving entries downward (via move or cut/paste) placed them further down than intended. The target position now correctly adjusts for entries removed before the insertion point in the same file.

## [v0.15.0] - 2026-03-30

### ✨ NEW FEATURES

- Snippet template selection menu for new entry creation (press 'n' to choose from shell-specific templates)
- Configurable snippet templates in config.toml with external file support via [template_paths]

## [v0.14.2] - 2026-03-30

### 🐛 FIXED

- Fix Bash parser failing when comments inside function/scriptblock contain unbalanced braces (e.g. `# test {` or `# test }`). Braces in comments are now correctly ignored by `count_braces_outside_quotes` and `count_parens_outside_quotes`.

## [v0.14.1] - 2026-03-30

### 🐛 FIXED

- Fix detail popup last line unreachable when word-wrap produces more visual lines than character-level calculation (e.g. long file paths + values)

## [v0.14.0] - 2026-03-29

### ✨ NEW FEATURES

- Add PowerShell ScriptBlock entry type (`EntryType::ScriptBlock`) for pipeline blocks (`| ForEach-Object { ... }`) and scriptblock assignments (`$block = { ... }`), distinguished from generic Code entries with dedicated color (LightMagenta)
- Add detail popup scrolling with j/k, PageUp/PageDown, Home/End keys for long entries that exceed screen height

## [v0.13.1] - 2026-03-28

### 🐛 FIXED

- Preserve trailing blank lines when editing entries in the TUI editor (was stripping all trailing newlines instead of just the file-terminator newline)
- PowerShell ScriptBlock and control structure parsing: adjacent merged comments and code blocks are no longer absorbed — they remain separate entries, matching Bash behavior

## [v0.13.0] - 2026-03-27

### ✨ NEW FEATURES

- Add PowerShell `do/while` and `do/until` loop detection as control structures
- Add PowerShell `class` and `enum` type detection as control structures
- Add PowerShell `Import-Module` parsing as Source entries
- Add PowerShell single-quoted Here-String (`@'...'@`) support for environment variables
- Add PowerShell block comment (`<# ... #>`) support
- Add PowerShell pipeline block (`| { ... }`) and scriptblock assignment detection
- Port Bash merging logic to PowerShell: comment merge-down, trailing blank absorption, adjacent code merge

### 🔧 CHANGED

- Extract `merge_pending_with_structured` and `entry_to_trailing_pending` to `pending.rs`

### 🐛 FIXED

- Fix detail popup height: calculate visual line count accounting for word-wrap instead of counting logical lines, preventing value lines from being clipped when file paths or long values wrap to multiple rows
- Fix adjacent comment merging: a comment block that absorbs a trailing blank is now sealed and cannot merge with subsequent comments or code — they become separate entries

## [v0.12.0] - 2026-03-27

### ✨ NEW FEATURES

- Add Windows-style environment variable expansion (%VAR%)
- Improve PowerShell path query UTF-8 encoding handling
- Skip empty paths and unresolved variables in config
- Improve TUI scroll offset management for better cursor visibility

## [v0.11.0] - 2026-03-26

### ✨ NEW FEATURES

- Multi-step undo (z) and redo (y) with 20-operation history
- Enhanced delete prompt shows raw config pattern and affected file paths
- Remark toggle (r key) for single entry and multi-selection
- Add file path to config with 'a' key (interactive file browser)
- Remove file from config with 'd' key on FileHeader
- Startup file validation with readonly mode for missing/unreadable files
- Display version number in TUI title bar (right-aligned, gray color)
- Edit entry produces multiple entries from parsed content
- Merge adjacent code entries in parser
- Expand $PROFILE by querying PowerShell on Windows
- Insert new entry at file beginning when on FileHeader
- Rebound keys and added copy operation
- Line number auto-recalculation after mutations
- FileHeader move mode with detail popup e/r, remark selection fix, move skip blocked

### 📝 DOCUMENTATION

- Update help text with multi-step undo and redo
- Add implementation plan for undo/redo & config delete prompt
- Add multi-step undo/redo & config delete prompt design spec
- Add TUI enhancements batch 2 design spec
- Update CLAUDE.md key bindings
- Fix undo restore for file count changes

### 🧪 TESTING

- Add multi-step undo/redo integration tests (29 test cases)

## [v1.0.0] - 2024-12-19

### 🚨 BREAKING CHANGES

**Architecture Refactoring - Multi-File Support**

This release represents a complete refactoring from single-file to multi-file shell configuration management. Many CLI flags and features have been removed or changed.

**Removed Features:**
- Import/export functionality (`--import`, `--export`, `-i`, `-e` flags)
- Backup system (automatic backups removed)
- Cache management (`--clear-cache` flag)
- File type validation (`--check` command)
- Format/sort operations (`--format`, `--sort` flags) 
- Single-file flags (`-f`/`--file`, `-t`/`--type`)
- Batch operation flags (`--on-conflict`, `-y`/`--yes`)

**Changed Configuration:**
- Config path unified to `~/.config/wenv/` on all platforms (previously macOS used `~/Library/Application Support/`)
- Config format changed from single shell file paths to `[files.bash]`, `[files.zsh]`, `[files.powershell]` sections with path lists
- Removed `[format]`, `[backup]`, `[cache]` config sections

### ✨ NEW FEATURES

- **Multi-File Tree View**: Interactive TUI with expandable/collapsible file tree
- **Cross-File Operations**: Cut, copy, paste entries between different configuration files  
- **Undo System**: Full undo support for all operations (restores all files atomically)
- **External Editor Integration**: Edit entries with your `$EDITOR` (vim, nano, VS Code, etc.)
- **Fuzzy Search**: Real-time search/filter across all expanded files
- **Config-Based File Lists**: Define which files to manage in `~/.config/wenv/config.toml`
- **Multi-Selection**: Select multiple entries with visual indicators
- **Source Mode**: File selection prompt with `wenv .` or `wenv --source`

### 🔧 CHANGED

- **CLI Interface**: Simplified to only `--shell`, `--source`, `--config` flags
- **Usage**: `wenv` (TUI), `wenv .` (source mode), `wenv -s bash` (force shell), `wenv --config` (open config)
- **TUI Navigation**: Added extensive key bindings for tree navigation, selection, editing
- **Shell Detection**: Runtime-only detection (no config-based shell preference)
- **Data Model**: New `ShellProfile`, `ProfileFile`, `ListItem` structures for multi-file support

### 📝 DOCUMENTATION

- **CLAUDE.md**: Updated for new architecture, TUI operations, multi-file model
- **README.md**: Completely rewritten with usage examples, TUI key bindings, configuration format
- **Tests**: Added `tests/tui_logic_tests.rs` with 10 comprehensive TUI operation tests

### 🗂️ CODEBASE CHANGES

- **Removed ~2500 LOC**: Eliminated checker, backup, cache, import/export, unused utilities
- **Added TUI modules**: app, ui, keys, state, selection, operations, editor, search, list
- **Simplified CLI**: Reduced from 15+ flags to 3 essential flags
- **Entry Model**: Added `file_index` field for multi-file tracking

---

## [v0.10.0] - 2026-03-25

### 🚨 BREAKING CHANGES

**Complete Multi-File Architecture Refactoring**

This release represents a complete architectural overhaul to support multi-file shell configuration management through a modern TUI interface.

**Removed Features:**
- Single-file management (TUI now manages multiple files simultaneously)
- Legacy CLI flags simplified to essential flags only

### ✨ NEW FEATURES

- **Multi-File Tree View TUI**: Interactive terminal interface with expandable/collapsible file tree for managing multiple config files
- **Cross-File Operations**: Cut, paste, and move entries between different configuration files
- **Fuzzy Search with Real-Time Matching**: Search across all expanded files with per-character highlighting in name and value fields
- **Advanced Selection System**: Support for single selection, multi-selection (Space), and range selection (Shift+Arrow) with visual indicators
- **Full Undo/Redo**: Complete undo support for all operations (delete, cut, paste, edit) that restores all files atomically
- **External $EDITOR Integration**: Edit entries directly with your configured editor (vim, nano, VS Code, etc.)
- **Drag-Style Move Across Files**: Move entries to different files by targeting file headers or specific entry positions
- **Entry Detail Popup**: Press '?' to view detailed information about selected entries
- **Enhanced Search Navigation**: Home/End/PageUp/PageDown keys in search mode with match wrapping
- **Config-Based File Lists**: Define which files to manage in `~/.config/wenv/config.toml` with `[files.*]` sections

### 🔧 CHANGED

- **CLI Interface**: Simplified to only `--shell`, `--source`, `--config` flags
- **Configuration Format**: Multi-file configuration with `[files.bash]`, `[files.zsh]`, `[files.powershell]` sections
- **Selection UX**: Fixed shift-anchor for range selection, commits ranges on non-shift operations
- **Search UX**: Improved with Home/End navigation, per-character highlighting, better visual feedback
- **Undo Preservation**: Undo snapshots now preserve dirty state for all files
- **Entry Value Architecture**: All entry types store complete raw syntax including keywords, options, quotes
- **TUI Key Bindings**: Comprehensive key mapping with help screen showing all shortcuts

### 🗂️ CODEBASE CHANGES

- **New TUI Modules**: app, ui, keys, state, selection, operations, editor, search, list modules
- **Data Model**: New `ShellProfile`, `ProfileFile`, `ListItem` structures for multi-file support
- **Removed ~5900 LOC**: Eliminated checker, backup, cache, import/export, unused utilities modules
- **Simplified Formatters**: Direct entry.value usage without syntax reconstruction
- **Test Coverage**: Added 11 comprehensive TUI logic tests

### 📝 DOCUMENTATION

- **CLAUDE.md**: Updated for new architecture, multi-file data model, TUI operations
- **README.md**: Complete rewrite with usage examples, key bindings, configuration format

### 🐛 FIXED

- **PATH Entry Merging**: Correctly parse and merge PATH entries with complete export syntax
  - Root cause: `merge_path_definitions()` was directly splitting `entry.value` (which contains complete syntax like `export PATH="/usr/bin:$PATH"`) instead of extracting the value part first
  - Solution: Added `extract_path_value()` helper function to extract value from various export formats (quoted/unquoted/concatenated)
  - Now correctly merges: `export PATH="/dir1:/dir2:$PATH"`

---

## [0.9.0] - 2026-01-27

### Added
- **TUI: Entry Template Generation for Add Feature**
  - Add entry now pre-fills syntax templates with intelligent cursor positioning
  - Bash/Zsh templates: `alias =''`, `() {\n    \n}`, `export =''`, `source `, `# `
  - PowerShell templates: `Set-Alias  ''`, `function  {\n    \n}`, `$env: = ''`, `. `, `# `
  - Cursor automatically positioned at first input location (name or value)
  - Reduces syntax errors and improves user experience
  - Code/Comment types remain blank for free-form input

- **Docs: Configuration and Data Directories**
  - README now documents platform-specific paths for config files, i18n language files, and backups
  - Added installation guide for external language files
  - Clear documentation of configuration directory structure

### Fixed
- **Parser: Fix Alias/EnvVar/Source Trailing Blank Lines Preservation**
  - Fixed bug where trailing blank lines after Alias/EnvVar/Source entries would disappear in TUI edit mode
  - Root cause: Multi-line alias/env parsing was calling `extract_quoted_value()`, storing only quoted content instead of complete syntax
  - Root cause: `entry_to_trailing_pending()` was setting outdated `value` field that shadowed the updated `lines` after blank absorption
  - Solution: Unified all entry types to use `raw_content` (from `lines`) in `build_entry_from_pending()`
  - Solution: Removed `extract_quoted_value()` call for multi-line alias/env (preserves complete syntax per Raw Value Architecture)
  - Solution: Added `PendingBlock::is_structured_entry()` helper to distinguish structured entries from Comment/Code
  - Impact: Alias/EnvVar/Source now correctly preserve trailing blanks like Function/Code/Comment already did
  - All 221 tests passing

- **Code Quality: Fix Clippy Warnings**
  - Fixed manual string strip warning (use `strip_prefix` instead of manual slicing)
  - Added `#[allow(dead_code)]` for unused formatter methods (reserved for future use)
  - All Clippy warnings resolved

### Changed
- **Parser & TUI: Enhanced Entry Parsing and Editing UX**
  - TUI editing now hides Name field for all entry types (only shows Value field for consistency)
  - Name is auto-extracted from Value after editing (for Alias/Function/EnvVar/Source) or generated from line numbers (for Code/Comment)
  - Comment + structured entry (Alias/Function/EnvVar/Source) now merge into single entry
  - Multi-line parenthesis structures (e.g., `plugins=(...)`) now recognized as single Code entry
  - Anonymous functions (`() { ... }`) now recognized and named with pattern `(fL<start>-L<end>)`
  - Improved parser accuracy for complex shell configurations

- **BREAKING: Raw Value Architecture Refactoring**
  - `Entry.value` now stores complete raw syntax (including keywords, options, quotes)
  - `Entry.raw_line` field removed (redundant with new value semantics)
  - Parsers store full command syntax in value (e.g., `"alias ll='ls -la'"` instead of `"ls -la"`)
  - Formatters simplified to directly return `entry.value` (no syntax reconstruction)
  - Comment/blank lines can now merge with structured entries (Alias, Function, EnvVar, Source)
  - `Entry.name` and `entry_type` remain purely for UI identification and filtering
  - TUI editing now shows/edits complete syntax directly
  - **Migration**: Existing entries in memory will parse correctly, no user action needed
  - **Impact**: Internal architecture change; external behavior remains the same

- **Config: Merge PowerShell Cache into config.toml**
  - PowerShell profile path cache now stored in `[cache]` section of `config.toml`
  - Automatic migration from old `.path_cache.toml` to `config.toml` on first run
  - Old `.path_cache.toml` file removed after successful migration
  - User can manually edit cache paths in config.toml if needed

  - Clear documentation of configuration directory structure

## [0.8.0] - 2026-01-24

### Changed
- **I18n: External Language File Support**: Support loading translations from `~/.config/wenv/i18n/{lang}.toml` (2026-01-24)
  - Binary only embeds English (reduces size, keeps fallback)
  - Set `language = "zh-TW"` in config to load external zh-TW.toml
  - Falls back to English if external file missing or invalid
  - Community can provide translations without recompiling
  - Add `language` field to `UiConfig` (defaults to "en")

### Added
- **I18n: Traditional Chinese Translation**: Add complete zh-TW translation file with all 230+ message keys (2026-01-23)
  - Full UI localization including format preview and toggle comment messages
  - File location: `~/.config/wenv/i18n/zh-TW.toml` or `assets/i18n/zh-TW.toml`
- **I18n: Format Preview \u0026 Toggle Comment Messages**: Add i18n support for format preview and toggle comment UI messages (2026-01-23)
  - Format preview sorting messages (aliases, functions, environment variables, sources)
  - Grouping entries message
  - "No changes needed" message
  - Toggle comment status messages (single/multiple entries)
- **CLI: Config File Editor**: Add `-c/--config` flag to open wenv config file in $EDITOR (2026-01-23)
  - Uses $EDITOR environment variable (defaults to vi/notepad)
  - Quick access to edit language, format, and backup settings
- **I18n: TOML Language Files**: Refactor i18n from hardcoded Rust to TOML-based language files (2026-01-23)
  - English messages embedded in binary as fallback (`assets/i18n/en.toml`)
  - External language files loaded from `~/.config/wenv/i18n/{lang}.toml`
  - Supports dynamic loading without recompilation
  - **TUI fully localized**: All UI elements now use i18n
    - Status bars for all modes (Normal, Searching, Editing, Moving, etc.)
    - All popups (Search, Detail, Help, Confirm, Type Selection, Edit)
    - Dynamic status messages (Selection cleared, Moving entries, etc.)
    - Help popup with complete keyboard shortcuts
    - Over 60+ new message keys added for comprehensive coverage
  - Sample Chinese (zh-TW) translation included
  - Note: CLI command output messages still use hardcoded English
- **I18n: Popup Translations & Key Consolidation** (2026-01-23)
  - 彈窗翻譯改善：Add Entry、編輯值、條目詳情的快捷鍵提示完整中文化
  - 新增多個 i18n 鍵值支援彈窗元素國際化
  - 合併重複的 i18n 鍵值：
    - `tui_detail_type/name/value` + `tui_edit_field_type/name/value` → `label_type/name/value`
    - `tui_entry_added` + `tui_msg_entry_added` → `msg_entry_added`
    - `file_formatted` + `tui_file_formatted` → `msg_file_formatted`

### Fixed
- **I18n: TOML Duplicate Keys**: Fix TOML parsing errors caused by duplicate keys (2026-01-23)
  - Removed duplicate help field definitions from TOML files
  - Cleaned up old "TUI help text" section that conflicted with new detailed shortcuts
  - Synchronized Messages/MessagesToml structs with actual TOML file contents
  - Updated ui.rs to use correct new field names (tui_help_format_file, tui_help_help_key)
- **Language Config**: Add `cht`/`chs` as recognized language abbreviations (2026-01-23)
  - `cht` now maps to Traditional Chinese (zh-TW)
  - `chs` now maps to Simplified Chinese (zh-CN)
- **Format Order Config**: Fix `format.order.types` config being ignored (2026-01-23)
  - Format command now respects configured type order (e.g., `["env", "alias", "func", "source"]`)
  - Previously used file's original order of first occurrence instead of config

## [0.7.2] - 2026-01-23

### Changed
- **Performance: Binary Size Reduction**: Optimized release build configuration and replaced heavy dependencies (2026-01-23)
  - Binary size reduced from 9.5MB to 4.1MB (56.8% reduction)
  - Replaced `reqwest` with `ureq` for lighter HTTP handling
  - Replaced `chrono` with `time` crate for smaller footprint
  - Added release profile with `opt-level='z'`, `lto=true`, `strip=true`

### Added
- **Performance: PowerShell Path Caching**: Cache PowerShell profile paths to avoid slow shell startup on Windows (2026-01-23)
  - First run queries PowerShell for $PROFILE path and caches result in `~/.config/wenv/.path_cache.toml`
  - Subsequent runs read from cache (expected ~10x speedup on Windows)
  - Cache validates path existence and re-queries if invalid
  - New `--clear-cache` flag to force cache refresh
- **Performance: Backup Cleanup Frequency Control**: Reduce backup cleanup overhead (2026-01-23)
  - Cleanup now runs every 10 backups or after 1 hour (whichever comes first)
  - Previously ran on every backup operation

## [0.7.1] - 2026-01-22

### Changed
- **TUI Unified Selection Mode**: Simplified selection system with single unified mode (2026-01-22)
  - 's' key and Shift+arrow both enter selection mode
  - Arrow keys move cursor without clearing selection in selection mode
  - ESC is the only way to exit selection mode and clear selections
  - Shift+arrow now extends selection without clearing existing non-contiguous selections
  - Releasing Shift and pressing again from new position establishes new anchor
  - Removed distinction between "contiguous" and "non-contiguous" selection modes

### Fixed
- **TUI Move Mode Selection State**: Fixed selection state tracking when cancelling move operation (2026-01-22)
  - ESC in move mode now correctly restores selection to original entries instead of moved positions
  - Example: Selecting entries 1,3,5 → moving to position 8 → ESC now keeps 1,3,5 selected (not 8,9,10)
  - Move confirmation now properly clears saved state to prevent memory leaks

## [0.7.0] - 2026-01-21

### Fixed
- **Bash EnvVar Empty Value Formatting**: Fixed empty environment variables to use quoted format `export VAR=''` instead of `export VAR=` (2026-01-21)
- **TUI Editing Stability**: Fixed potential crashes when editing Function/EnvVar entries to empty values (2026-01-21)
  - Use `split_lines_preserve_trailing()` to correctly handle line counts
  - Add safety check to prevent empty formatter output
- **TUI Source NAME Auto-Extraction**: Fixed formatter to write name as comment suffix when saving Source entries (2026-01-21)
  - Source entries with custom names are now saved as `source path # name`
  - Applies to both Bash (`source path # name`) and PowerShell (`. path # name`)
  - Line number pattern names (e.g., "L10") are ignored and not written as comments
- **TUI External Editor Dirty Flag**: Fixed ESC confirmation popup not appearing after editing with 'o' key (2026-01-21)
  - `dirty` flag is now set when external editor modifies the temp file
  - ESC now correctly prompts for save confirmation after external edits
- **TUI Multi-Select Move**: Fixed entries disappearing when moving multiple selected entries (2026-01-21)
  - `confirm_move` now regenerates file from current entry order using formatter
  - Avoids issues with outdated line numbers by rebuilding entire file content

### Added
- **TUI Source Path Validation**: Validate Source entry paths for empty and invalid characters (2026-01-21)
- **TUI Source NAME Auto-Extraction**: Automatically extract filename as NAME from Source path when NAME is empty (2026-01-21)
- **TUI PowerShell Alias Value Validation**: Validate that PowerShell alias values are not empty (2026-01-21)
- **TUI Non-Contiguous Selection Mode**: Press 's' to enter selection mode and toggle individual entries (2026-01-21)
  - 's' key toggles non-contiguous selection mode and toggles current entry in/out of selection
  - Navigate with arrow keys without clearing selections
  - Delete/move operations work on all selected entries
  - Escape key exits non-contiguous mode
  - Switching to search mode ('f') automatically clears non-contiguous selections
- **TUI Open Temp File**: Press 'o' to open the complete temp file in $EDITOR (2026-01-21)
  - Opens full temp file (not limited to specific entry)
  - TUI suspends during editing and resumes after editor exits
  - Changes are automatically reloaded into TUI
- **TUI Non-Contiguous Move Consolidation**: When moving multiple non-contiguous entries, they are automatically consolidated into a continuous block (2026-01-21)
  - All selected entries move to follow the first selected entry
  - Entries become continuous and can be moved as a block
  - ESC key uses undo stack to restore original positions

### Changed
- **TUI List Value Display Length**: Increased value display length from 40 to 100 characters (2026-01-21)
- **PowerShell Alias Format**: Wrap alias values with single quotes for consistent quoting (2026-01-21)
  - `Set-Alias ll Get-ChildItem` → `Set-Alias ll 'Get-ChildItem'`
- **TUI List Rendering**: Refactored header offset to use `LIST_HEADER_OFFSET` constant (2026-01-21)
- **CLI Short Flag for --shell**: Changed from `-S` to `-s` (BREAKING) (2026-01-21)
  - `-s` now maps to `--shell` instead of `--source`
  - To open editor, use `--source` (full flag) or `wenv .` (positional argument)
- **TUI Save Keybinding**: Changed from 's' to 'w' (2026-01-21)
  - 'w' now saves to original file
  - Ctrl+S still works as alternative
  - 's' key freed for non-contiguous selection mode
- **TUI Column Order**: Reordered columns from TYPE→NAME→LINE→VALUE to NAME→TYPE→LINE→VALUE (2026-01-21)
  - Applies to main list view and delete confirmation popup
  - NAME column now appears first for better readability
- **Parser Signature Standardization**: Unified parse method signatures across all shell parsers (2026-01-21)
  - Introduced `ParseEvent` enum as standardized return type for all `try_parse_*` functions
  - ParseEvent variants: `Complete(Entry)`, `Started { entry_type, name, boundary, first_line }`, `None`
  - Renamed Bash `try_parse_export` → `try_parse_env` for consistency with PowerShell
  - Removed custom result enums (`AliasParseResult`, `ExportParseResult`) in favor of unified `ParseEvent`
  - PowerShell `try_parse_env` now returns `ParseEvent::Started` for Here-String detection (previously separate `detect_env_heredoc_start`)
  - All parsers now follow standard signatures: `try_parse_alias/env/source(line, line_num) -> ParseEvent`
  - Benefits: Easier to add new shell parsers (e.g., ZshParser, FishParser) with clear contract
  - Internal change only - no user-facing API modifications
- **TUI Selection Unification**: Unified selection mechanism to use only `selected_indices` for both continuous and non-contiguous selections (2026-01-21)
  - Removed `selected_range` field in favor of single `selected_indices` HashSet
  - Shift+Up/Down now populates `selected_indices` instead of maintaining separate range
  - Simplified selection logic and eliminated inconsistencies between selection modes

### Fixed
- **PowerShell Source Detection**: Allow any file path for dot-sourcing, not just `.ps1` files (2026-01-21)
  - `. .\config` is now correctly recognized as Source entry
- **TUI Screen Tearing on Shell Validation Failure**: Fixed screen corruption when shell validation command fails (2026-01-21)
  - Root cause: `eprintln!()` output to stderr during TUI mode corrupts display
  - Fix: Return error through UI message popup instead of printing to stderr
- **PowerShell Parser Comment/Code Merge**: Fixed missing Comment/Code merging and upgrade logic in PowerShell parser (2026-01-21)
  - PowerShell parser now correctly merges Comment + non-blank Code → Code (type upgrade)
  - Non-blank Code entries now absorb trailing blank lines
  - Control structures now absorb trailing blank lines
  - Comments can merge into control structures (seed block with pending content)
  - Aligned PowerShell parser behavior with Bash parser for consistent Comment/Code handling
- **TUI Screen Artifacts After External Editor**: Fixed black borders and artifacts after returning from external editor ('o' key) (2026-01-21)
  - Added full terminal redraw after resuming from editor
  - Ensures clean screen without leftover UI artifacts

### Improved
- **TUI Temp File Change Detection**: External editor changes are now detected before reloading (2026-01-21)
  - Compares file modification time before and after editor invocation
  - Only reloads if file was actually modified
  - Shows appropriate status message ("No changes detected" vs "Temp file reloaded after editing")

## [0.6.2] - 2026-01-20

### Changed
- **Code Simplification**: Removed deprecated and unused code
  - Deleted deprecated `FunctionBuilder` and `CodeBlockBuilder` (replaced by `PendingBlock`)
  - Removed placeholder `SyntaxChecker` (always returned empty results)
  - Extracted common `find_attached_comments` function from BashFormatter and PowerShellFormatter to shared module
  - Reduced code duplication by ~100 lines
- **Parser Refactored to Unified PendingBlock State Machine**: Major refactoring of parser architecture
  - Created `src/parser/pending.rs` with unified `PendingBlock` and `BoundaryType` abstractions
  - Both BashParser and PowerShellParser now use the same pending state machine pattern
  - Removed `Entry.comment` field (redundant with independent Comment entry type)
  - Removed `pending_comment` state variables from parsers
  - BoundaryType enums: Complete, BraceCounting, QuoteCounting, KeywordTracking, AdjacentMerging
  - Core concept: "First delimit the boundary of each entry, then produce the entry"
  - All entries now pass through pending state machine before becoming Entry objects

### Fixed
- **TUI Comment/Code Save Trailing Blank Line Loss**: Fixed trailing blank lines lost when saving Comment/Code entries
  - Root cause: `replace_line_range` had complex logic to decide whether to add terminator
  - Fix: Simplified to always add `\n` after replacement (value_buffer is separator format)
- **Parser Trailing Blank Line Preservation**: Fixed trailing blank lines being lost during parsing
  - Root cause: `content.lines()` treats `\n` as line terminator, so `"#\n\n"` → 2 elements instead of 3
  - Fix: Use `content.split('\n')` and handle file terminator vs entry trailing blanks correctly
  - Applied to both BashParser and PowerShellParser
  - Also fixed `replace_line_range` in TUI to use consistent line counting logic
- **Multi-line Alias Parsing Precedence**: Fixed multi-line alias detection being bypassed by noquote pattern
  - Root cause: `ALIAS_NOQUOTE_RE` was checked before `ALIAS_MULTILINE_START_RE` in `try_parse_alias()`
  - This caused `alias test1='123` to be incorrectly parsed as complete alias with value `'123` instead of multi-line start
  - Fix: Move multi-line check before noquote check, matching the order in `try_parse_export()`
- **Multi-line Export Formatter**: Use single quotes for multi-line env vars to match parser expectations
  - Root cause: `format_export()` used double quotes for multi-line values, but parser only detects single-quote multi-line
  - Fix: Prefer single quotes in `format_export()` like `format_alias()`, fall back to double quotes only when value contains single quotes

### Fixed
- **Formatter Preserves Original Format**: Unedited Alias/EnvVar/Source entries now preserve original format using `raw_line` (2026-01-20)
  - Root cause: `format_entry()` always rebuilt from `name`/`value`, potentially losing original quoting style
  - Fix: Prioritize `raw_line` in `format_entry()` for Alias/EnvVar/Source types when available
  - Edited entries (no `raw_line`) correctly use formatting methods
- **Multiline Alias/EnvVar Writing**: Fixed multiline value formatting in Bash/PowerShell formatters (2026-01-20)
  - Added multiline detection in `format_alias()`: uses single quotes when safe, double quotes with escaping when needed
  - Added multiline detection in `format_export()`: uses double quotes with proper escaping
  - This ensures edited multiline values produce valid shell syntax
- **Trailing Empty Lines Loss Bug**: Fixed issue where trailing empty lines in Comment-prefixed merged entries would be lost on each save (2026-01-19)
  - Root cause 1: Parser used `split_lines_preserve_trailing` which incorrectly handled `raw_line` format (N lines with N-1 newlines)
  - Fix: Use `raw.split('\n')` directly for `raw_line` since newlines are separators, not terminators
  - Root cause 2: TUI update used line-based manipulation which lost line count during replacement
  - Fix: For Comment/Code entries, use direct byte-range replacement (`replace_line_range`) instead of line-based manipulation
  - This preserves exact content including all trailing empty lines without any parsing/formatting

### Changed
- **TUI Comment/Code Display Enhancement**: Use `raw_line` for Comment/Code entries in info view and delete prompts (2026-01-19)
  - Detail popup now shows full `raw_line` content for multi-line Comment/Code entries
  - Single-entry delete confirmation shows full `raw_line` for Comment/Code
  - Multi-entry delete confirmation now shows TYPE NAME LINE VALUE columns (matching main list format)
- **Parser Comment+Control Structure Merge**: Comment blocks preceding control structures now merge into single Code entry (2026-01-19)
  - Comment + (optional blank lines) + control structure (if/while/for/case) → merged Code entry
  - Completed control blocks now become pending to absorb trailing blank lines
- **Parser Merge Rules Enhancement**: Enhanced Comment/Code merge behavior (2026-01-19)
  - Comment + non-blank Code + trailing blank lines now merge as single Code entry (previously blank lines caused separation)
  - Code entry value now displays first line (Comment's content for upgraded entries) for consistent TUI list display
  - `raw_line` remains source of truth containing complete original content
- **TUI Move Logic Fix**: Refactored move operation using marker-based approach (2026-01-19)
  - Fixed issue where moving entries down would insert at wrong position due to line number invalidation after extraction
  - Uses unique marker to calculate correct insert position before content modification
- **Parser Comment/Code Raw String Simplification**: Refactored Comment/Code handling to use raw_line as source of truth (2026-01-19)
  - Comment and Code entries now store full raw line in `value` field (including leading whitespace)
  - Removed `.comment` field storage in `merge_trailing` - `raw_line` contains complete original content
  - TUI editing for Comment/Code now uses `raw_line` to preserve comments and empty lines
  - Fixed cursor navigation for trailing newlines in multi-line value editing
  - Type upgrade logic preserved: Comment + non-blank Code → Code

## [0.6.1] - 2026-01-18

### Changed
- **TUI Delete Confirmation**: Enhanced delete popup to show full entry details (Type, Line, Name, Value) for single entry deletion, and summary list for multi-select deletion. Added scroll support for reviewing long entries before deletion.

## [0.6.0] - 2026-01-18

### Added
- **Zsh Shell Support**: Auto-detect Zsh from `$SHELL` environment variable and file patterns (`.zshrc`, `.zprofile`, `.zshenv`, etc.)
- **Positional File Path Argument**: Allow specifying config file path as positional argument (e.g., `wenv /path/to/file`)

## [0.5.1] - 2026-01-17

### Fixed
- **TUI Search Mode ESC Key**: ESC now properly closes search mode (clears highlights) instead of quitting the application when search is active

## [0.5.0] - 2026-01-16

### Added
- **TUI Search Mode**: Press `f` to search entries by Name and Value with PageUp/PageDown navigation between matches
  - Search input with live match count display
  - Highlighted search matches in the entry list
  - Persistent search query even after exiting search mode
  - Navigate matches with PageUp/PageDown

### Changed
- Format function key changed from `f` to `r` to accommodate search mode

## [0.4.1] - 2026-01-15

### Fixed
- **Windows Path Encoding**: Fixed issue where non-ASCII characters in PowerShell profile path (e.g., "Documents" in other languages) were incorrectly decoded, causing "file not found" errors.

## [0.4.0] - 2026-01-15

### Added
- **Undo/Redo support**: Full undo/redo functionality with Ctrl+Z/Ctrl+Y
  - Tracks up to 50 operations in history
  - Works for all temp file modifications (add, edit, delete, move, paste, toggle comment)
  - Memory-efficient snapshot-based implementation
  - No impact on visual buffer rendering
- **Editor Shortcut**: Support `wenv .` to quickly open the configuration file in the default editor
- **Copy/Paste Shortcuts**: Added Alt+C/V as alternative keybindings for copy/paste in TUI

### Changed
- **PowerShell Detection**: Improved profile path detection to better respect standard Windows PowerShell locations
- **TUI UX**: Simplified save hotkey and visual improvements

## [0.3.0] - 2026-01-14

### Added
- **PowerShell Here-String support**: Environment variables can now use multi-line Here-String syntax (`$env:VAR = @"...@"`)
- **Comment association**: Comments immediately before entries now follow their associated entries when reordering
- **Integration tests**: Added PowerShell heredoc integration tests

### Changed
- TUI interface enhancements for better user experience
- Improved PowerShell parser to handle multi-line environment variable values
- Enhanced Bash and PowerShell formatters to preserve comment-entry relationships

## [0.2.0] - 2026-01-14

### Added
- Manual workflow dispatch trigger for GitHub Actions release builds

### Fixed
- Windows platform shell detection logic build error

## [0.1.0] - 2026-01-13

### Added
- **Interactive TUI interface**: Full-featured terminal user interface for managing shell configurations
  - Browse and search all entries (aliases, functions, environment variables, source statements, code blocks, comments)
  - Add, edit, and delete entries interactively
  - Real-time duplicate detection and syntax validation
  - Automatic backup before saving changes
- **Bash parser**: Comprehensive support for parsing `.bashrc`, `.bash_profile`, and `.profile`
  - Alias detection with single and double quote support
  - Function detection with multi-line support
  - Environment variable detection (export statements)
  - Source statement detection
  - Code block detection
  - Comment preservation
  - Control structure awareness (skip definitions inside if/while/for/case blocks)
- **PowerShell parser**: Support for PowerShell profile files
  - Alias detection (`Set-Alias`)
  - Function detection with multi-line support
  - Environment variable detection (`$env:VAR`)
  - Source statement detection (`. file.ps1`)
  - Comment preservation
- **Quick action flags**: Non-interactive command-line operations
  - `--import <SOURCE>` - Import entries from file or URL
  - `--export <OUTPUT>` - Export entries to file
  - `--source` - Open configuration file in $EDITOR
  - `--type <TYPE>` - Filter entries by type (for export)
  - `--on-conflict <STRATEGY>` - Handle import conflicts (ask/skip/overwrite)
- **Validation system**:
  - Duplicate entry detection
  - Syntax validation
  - Real-time feedback in TUI
- **Backup system**: Automatic backups before any modifications
  - Backup location: `~/.config/wenv/backups/<shell>/`
  - Timestamped backup files
  - Auto-triggered on save in TUI mode
- **Multi-language support**: English and Traditional Chinese (繁體中文)
- **Cross-platform support**: Windows, Linux, and macOS
- **Shell auto-detection**: Automatically detects shell type from file path and content
- **Lenient parsing**: Skips unparseable lines with warnings instead of failing
- **CLI argument parsing**: Powered by clap with comprehensive help messages
- **URL import support**: Import configurations directly from URLs

### Technical Details
- Trait-based architecture for extensibility (Parser, Formatter, Checker)
- Regex-based parsing with lazy_static patterns
- Builder pattern for multi-line entry construction
- Automatic backup creation before write operations
- Support for both GNU and musl libc on Linux
- TUI powered by ratatui and crossterm
