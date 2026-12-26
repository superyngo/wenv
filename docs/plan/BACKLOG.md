# Backlog
Status: In progress

The single living tracker for open follow-ups. Rows move to **Done** with the closing commit; never deleted.

## Open

| ID | Item | Evidence | Verified | Priority | Effort | Acceptance |
|---|---|---|---|---|---|---|
| B1 | Rewrite `PENDING_STATE_MACHINE.md` in English against current code; fix stale `//!` docs | `docs/reference/PENDING_STATE_MACHINE.md` §2 and §5 cite `CodeBlockBuilder`, which no longer exists (`src/parser/builders/` has `CommentBlockBuilder`, `QuotedValueBuilder`); `src/parser/mod.rs` module docs and `src/parser/bash/control.rs` still name it | 2026-11-19 | Low | M | Every symbol named in the doc and in `src/parser/**` `//!` docs exists in `src/` |
| B2 | Verify `PARSER_FLOW.md` against current parsers | `docs/reference/PARSER_FLOW.md`; `src/parser/pending.rs` `PendingBlock`, `BoundaryType` | 2026-11-20 (symbols exist; claims unchecked) | Low | S | Claims checked; doc covers PowerShell as well as Bash |
| B3 | Add missing `LICENSE` file | `README.md` links `LICENSE`; `Cargo.toml` `license = "MIT"`; no file in repo | 2026-11-20 | Medium | S | `LICENSE` (MIT) exists at repo root; README link resolves |
| B4 | Decide the round-trip audit probe: integration test in `tests/` or discard | `docs/audit/2026-09-29-code-audit.md` §Method cites gitignored `docs/tmp/claude-scratch/audit-probe/` (`roundtrip`), a cargo crate importing `wenv` | 2026-11-20 | Low | S | Either a round-trip test exists in `tests/` and is named in `docs/reference/README.md`, or the user accepts the evidence is gone |
| B5 | Decide on tracked root binary `rust_out` | `rust_out` (Mach-O arm64) tracked at repo root | 2026-11-20 | Low | S | User decision recorded; file untracked or kept intentionally |
| B27 | `ShellType::default_config_path` is used only by its own test | `src/model/shell.rs`; found while closing audit L4 | 2026-12-26 | Low | S | Removed, or used |
| B28 | CI does not run on macOS: `macos-latest` is paused because GitHub had no free runners | `.github/workflows/ci.yml`; run 51862148324, macOS cancelled before any step on every attempt | 2026-12-26 | Medium | S | `macos-latest` is back in the matrix and passes; until then run the checks on a Mac before pushing |
| B30 | While moving a file (`m`), Home and End do not move the target, and the list does not scroll after a target that leaves the screen | `action_home`/`action_end` (`src/tui/app/navigation.rs`) handle `Moving` but not `MovingFile`, so they move the hidden cursor; the up, down and page actions change only `insertion_cursor`, while scrolling follows `cursor`. From reading the code, not reproduced | 2026-12-26 | Low | S | Home and End pick the first and last row, and the target stays on screen |

## Pending verification

| Item | Closed by | Verifies when | Fallback |
|---|---|---|---|
| B6 — GitHub Release page showed the commit message instead of the tag's notes: `actions/checkout` before v6.0.2, without a `ref:` input, replaces the annotated tag with its commit. The publish job in `.github/workflows/release.yml` now fetches the tag again before reading it | `fix: show the tag's notes on the GitHub Release page` (2026-12-23) | The next release's page shows the tag's notes without a manual edit | `gh release edit <tag> --notes-file <file>` |

## Awaiting external

None.

## Watching

None.

## Done

| ID | Item | Commit |
|---|---|---|
| D1 | Unclosed block at EOF kept as `Code`; `strip_quotes` lone-quote panic; indentation kept on structured entries; empty/BOM/CRLF/final-newline preserved; encoding decode with read-only fallback (audit C1, C2, H1, H2, H4, L1, L2, T3) | `4660a1b` |
| D2 | Atomic save with `.bak` for rc files and `config.toml` (audit C4) | `4660a1b` |
| D3 | Panic hook, `$EDITOR` arguments, non-TTY guards (audit C3, M3, M4) | `3c4e64f` |
| D4 | `run_edit_file` dirty guard, file move by pattern, undo/redo integrity (audit H3, H5, H6) | `4e1a955` |
| D5 | Cursor after drop, trash prompt, CJK-safe columns (audit M1, M2, M7) | `8ebd8b5` |
| D6 | Text input contract: Emacs shortcuts, Ctrl chords never insert (audit M6) | `ba0e884` |
| D7 | i18n per-key fallback, embedded zh-TW, `--lang`/`--no-color` (audit M5 partial, L5) | `63f9f6f` |
| D8 | `cargo audit` clean: ratatui 0.30, dropped unused deps, anyhow bump (audit H8, L3) | `4f834f1` |
| D9 | Regex statics, dead helpers/tests removed, CLI smoke tests, crate docs (audit L4, L8, T1, T2) | `ce377c0` |
| D10 | Release CI gate + least-privilege permissions (audit H7) | `7b492a2` |
| D11 | Shared Bash/PowerShell pending-block core (audit L7) | `ba5f02b` |
| D12 | Split `tui/app.rs`; `handle_action` is a ~190-line dispatcher (audit L6) | `a5e82a1` |
| D13 | Every user-visible TUI string in the i18n catalog, complete zh-TW (audit M5) | `bbaa628` |
| D14 | Popup panics on tiny terminals (found during audit verification) | `bbaa628` |
| D15 | Per-field `Ctrl+Z` undo in text inputs (audit M6 remainder) | `1c7672a` |
| D16 | Hermetic tests: `set_var` removed from integration tests (audit T4; one unique-name `set_var` remains in `add_env_var_pattern_resolves`, single reader) | `1c7672a` |
| B7 | Never write a file that could not be decoded (audit 2026-12-25 C1) | `4035333` |
| B10 | Read-only gaps in reload, drop, delete, cut and save (audit 2026-12-25 H3) | `4035333` |
| B12 | Unreadable file no longer ends the session or blocks startup (audit 2026-12-25 H6) | `4035333` |
| B11 | Backups in `~/.config/wenv/backups/` (audit 2026-12-25 H5) | `be1647a` |
| B8 | Ask before overwriting changes made on disk (audit 2026-12-25 H1) | `c987278` |
| B9 | Undo follows disk state and group layout (audit 2026-12-25 H2, H4) | `c987278` |
| B15 | Save-all (M3), startup crash (M1), unsaved-edit warnings (M2) (audit 2026-12-25) | `c987278`, `6c36b88` |
| B13 | One-line control blocks end on their own line (audit 2026-12-25 H7) | `c645c2a` |
| B14 | Default snippets built in; README install command works (audit 2026-12-25 H8) | `cc2171a` |
| B18 | CI on every push and pull request, passing on Linux, macOS and Windows (audit 2026-12-25 M6) | `7447f2e` |
| B21 | Unsaved edits of a group file deleted by another program survive a reload | `e58cbd2` |
| B22 | A comment joined to plain code stays apart from the entry below | `4732a99` |
| B16 | Config changes keep comments and layout in `config.toml` (audit 2026-12-25 M4) | `9590d44` |
| B17 | Heredocs, multi-line quotes, `\` continuations and function names with punctuation in the Bash parser (audit 2026-12-25 M5) | `3402fa7`, `5066f30` |
| B23 | Config paths added by another program, and lists of other shells, survive a config change | `cbf1332` |
| B24 | One-line aliases with escaped or joined quotes are aliases | `84636c2` |
| B25 | A top-level `{ … }` block is one entry | `3635b96` |
| B19 | Scenario tests for every reproduced state bug, including the startup prompts (audit 2026-12-25 M7) | `4035333`, `c987278`, `5ac2733` |
| B20 | Low-severity audit items (audit 2026-12-25 L1–L4, L6–L9); L5 declined: it changes no behaviour and puts the parsers at risk, revisit when a bug has to be fixed in both again | `392d36e`, `6a78139`, `6e62dac`, `d27f696` |
| B26 | Groups stay open after a file move, a cancelled move and a search; a failed config save reports only the failure | `b5ca69d` |
| B29 | During a search, moving a file steps from one file or group to the next | commit "fix: step between files when moving during a search" |
