# Accuracy and first run: one-line blocks, embedded snippets, CI
Status: In progress (approved 2026-12-25)

Closes backlog B13, B14 and B18. Findings: [audit](../audit/2026-12-25-code-audit.md) H7, H8, M6.

## Commits

### 1. One-line blocks no longer swallow later lines (H7)
The audit's fix (start minus end per line) is not enough. `if …; then # all done` opens a block today
only because ends are subtracted before starts; with a plain net it would count as closed and the body
would be split into entries. `count_control_end` also stops at one per line.

- `src/parser/bash/control.rs`: count keywords only where a command can start (line start, after `;`, `&`,
  `|`, `then`, `do`, `else`, `{`), outside quotes and comments, with no limit per line.
- `src/parser/pwsh/control.rs`: a control line whose braces balance outside quotes and comments is complete,
  including `do { … } while (…)` and `try { … } catch { … }`. `if (…)` with `{` on the next line stays open.
- `src/parser/{bash,pwsh}/mod.rs`: add starts before subtracting ends.
- PowerShell: `else`, `elseif`, `catch` or `finally` on the line after a one-line block stays in that
  block's entry.
- A one-line block becomes a Code entry and follows the existing rules for Code: a single comment above
  joins it, and neighbouring Code lines merge.

Tests, each seen failing first where the behaviour is wrong today:

| Input | Expected |
|---|---|
| `if …; then . x; fi`, then alias and export | three entries |
| `if a; then b; fi; if c; then d; fi`, then alias | alias separate |
| `if a; then if b; then` … `fi` … `fi` | one Code entry |
| `fi; done` closing two levels | block ends there |
| `if …; then # all done` and `while x; do echo done`, body below | still one Code entry (guard) |
| PowerShell one-line `if`, `do/while`, `try/catch`, then `Set-Alias` | alias separate |
| PowerShell one-line `if`, then multi-line `else {` | one Code entry (guard) |

Every sample must also rebuild byte for byte.

Found while building it, same counting code: `} else { … }` on one line and `else {` on its own line after
`}` now also stay in their PowerShell block, and a block left open inside parentheses is not tracked.

### 2. Default snippets built into the program (H8)
- `src/model/config.rs`: embed `Resources/snippets.toml` with `include_str!`; use it when no file is found.
  A file in the current search locations still wins. A broken file still stops the start, now naming its path.
- `README.md`: replace `cargo install wenv` with `cargo install --git https://github.com/superyngo/wenv`;
  snippets are no longer required beside the program; the picker key is `a`, not `n`.
- `docs/reference/ARCHITECTURE.md` and the code comments that call the file mandatory: same correction.
- Release archives keep `Resources/`.

### 3. Checks on every push and pull request (M6)
- New `.github/workflows/ci.yml`: fmt, clippy and tests on Linux, macOS and Windows; read-only permissions.
  `release.yml` is unchanged.
- The tests have not been run on Windows before. A failure there is reported, not fixed under this plan.

## Checks
- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` before every commit.
- Commit 1: open files with these samples in the built program, edit an alias below a one-line `if`, save,
  and compare the file on disk.
- Commit 2: run a release build in an empty home folder with no `Resources/` in any search location; then
  with an override file, and with a broken one.
- Commit 3: after the push, the workflow's run on GitHub is the check.

## Not included
Heredocs, multi-line double quotes and hyphenated function names (B17; its keyword-in-comment part is
covered by commit 1), B16, B19–B21, publishing to crates.io.
