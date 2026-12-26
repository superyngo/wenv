# The remaining audit items: aliases, `{ … }` blocks, paths, prompts, cleanup
Status: Shipped (2026-12-26)

CI passed on Linux and Windows at `d27f696`; the macOS job never started (no free runner), so macOS was checked by
running the tests on a Mac (backlog B28).

Closes backlog B24, B25, B19 (rest of audit M7) and B20 (audit L1–L9). Findings:
[audit](../audit/2026-12-25-code-audit.md), [backlog](BACKLOG.md). B24, B25, L7 and L9 were reproduced on 2026-12-25
through the library, at `e7ed556`; the others were checked in the source at that commit.

## Commits

### 1. One-line aliases with `\"` or `'\''` are aliases (B24, Bash and Zsh)
**Cause:** `ALIAS_JOINED_RE` reads such values, but `try_parse_alias` (`src/parser/bash/parsers.rs`) uses it only for
values over several lines.

**Fix:** use it for one line too. Its unquoted part stops accepting `;`, `&`, `|`, `<`, `>`, `(` and `)`, so a second
command on the line keeps the line as Code.

| Input | Now | Expected |
|---|---|---|
| `alias a="say \"hi\" x"`, `alias b='it'\''s x'`, `alias f=$'a b'` | Code | Alias |
| `alias c='x y' d='p q'`, `alias e="a b"; ls`, `alias e="a b";ls` | Code | Code (guards) |
| `alias g="$(echo "a b")"` | Code | Code: quotes nested in `$(…)` are not covered |

### 2. A top-level `{ … }` block is one entry (B25, Bash and Zsh)
**Cause:** the main loop (`src/parser/bash/mod.rs`) follows an open `{` only for functions and joined lines.

**Fix:** follow it on any line that leaves a `{` open.
**Safety rule:** only if a later line closes it. Otherwise the line is read as today, so a stray `{` cannot swallow the file.

| Input | Now | Expected |
|---|---|---|
| `check && {`, `alias d=1`, `}`; same with `{` alone | three entries | one Code entry |
| `{`, a function, `} always {`, `y`, `}` (Zsh) | three entries | one Code entry |
| `{` never closed, then `alias d=1` | alias listed | unchanged (guard) |
| `{ a; b; }`; `if a; then {` … `}` `fi` | right | unchanged (guards) |

**Visible effect:** aliases and exports inside such a block are no longer listed one by one, as already in an `if` block.
**Not covered:** `{ if x; then` on one line still ends at `fi`.

### 3. Paths and file owners (L3, L7, L9)
- **L9, `src/config/path_resolver.rs`:** `expand_env_vars` replaces by text, so with `A=/x`, `$A/$AB` becomes `/x//xB`.
  Replace each variable at its own place. `tilde_collapse` shows `/home/wenx` as `~x`; compare whole folder names.
- **L7, `src/utils/path.rs`:** `is_likely_text` rejects NUL bytes, which hides UTF-16 files in a folder or glob group.
  Accept files that start with a UTF-16 mark; wenv already reads and saves them.
- **L3, `src/utils/fs.rs`:** `atomic_write` keeps permissions but not the owner. Set owner and group on the new file
  before the permissions (Unix). If that is not allowed, save as today.

| Input | Expected |
|---|---|
| `$A/$AB`, `%A%/%AB%`; a value that itself contains `$B` | each variable once, values left as they are |
| Home `/home/wen`, path `/home/wenx/f`, `/home/wen`, `/home/wen/f` | `/home/wenx/f`, `~`, `~/f` |
| Folder with a UTF-16 LE file, a UTF-16 BE file and a binary | both text files listed, binary hidden |
| Save a file whose group is another of the user's groups | group kept |

### 4. Moving a file past a group, and the group prompt (L8)
- `execute_file_move` (`src/tui/app/placement.rs`) accepts only a file as the target. Accept a group too, using its
  pattern: moving down lands below the group, moving up above it. "Only one file" counts groups as well.
- `src/tui/ui.rs`: removing a group asks in the status bar only; show the same popup as the other prompts.

| Input | Expected |
|---|---|
| `a`, group, `b`: move `a` onto the group; move `b` onto the group | group, `a`, `b`; `a`, `b`, group |
| One file and one group | the file can be moved |
| The group also matches the file; move the file below it | the file is then shown inside the group; unsaved edits stay |
| `d` on a group | popup; `n` changes nothing |

Moving a group itself stays unsupported.

### 5. Tests for the startup prompts (B19)
Move `startup_file_check` from `src/main.rs` to `src/cli/startup.rs` and pass in the function that asks. No change in
behaviour; the tests answer in place of a terminal.

Cases: no terminal; answer no; create; create in a missing folder; creation fails, then keep; creation fails, then
remove, with a group in the list (the M1 crash); remove while another program added a path.

### 6. Unused code, and one `pwsh` start (L4)
- Remove `src/config/cache.rs`, `src/formatter/` (3 files), `is_dir_writable` and `extract_function_body`, with the
  tests that only cover them and the re-export in `src/lib.rs`. Nothing in wenv uses them. They stay in the git history.
- `$PROFILE` starts `pwsh` each time a path is resolved. Ask once per run and keep the answer in memory.
- `ARCHITECTURE.md`: remove `cache.toml` and the formatter.

An existing `cache.toml` on disk is left alone.

### 7. Dependencies and release workflow (L1, L2)
- Update only `trash` (5.4 uses `jiff` instead of the unmaintained `chrono`), `rustix` and `pin-project-lite`, with
  what they need. Expected: `cargo audit` without warnings.
- `.github/workflows/release.yml`, "Get tag message": pass the event name and tag through `env:`, as the check job does.
  The rest of the step stays, because B6 still waits for the next release.

### 8. Docs, and closing the records (L6)
- `README.md`: `--shell powershell` → `pwsh`; `cargo test --test integration` → a target that exists.
- `development.md`: `thiserror` is not declared. `CONTEXT.md`: only `docs/tmp/*-scratch/` is ignored.
- Close B19, B20, B24 and B25 after the GitHub run passes.

## Declined: L5
Merging the loops of the two parsers and splitting `action_confirm` changes no behaviour. The Bash loop now works on
joined statements and the PowerShell loop on lines, so they share less than at the audit. It would put the riskiest
code at risk for no visible gain. Revisit when a bug has to be fixed in both parsers again.

## Checks
- Each table row is a test; rows that change fail before the change. Parser rows also rebuild byte for byte.
- Commits 1 and 2: old and new parsers compared on the real scripts on this Mac. Every changed entry is explained, 0
  rebuild failures, and no script gains an entry that fails `bash -n` or `zsh -n`. 300,000 random line sequences with
  braces and quotes: no panic, no mismatch.
- Built program: delete an alias next to a `{ … }` block; move a file past a group; remove a group; answer the startup
  prompts in a terminal.
- Commit 7: `cargo audit`; the workflow step's script run locally with both event types. The workflow itself runs only
  at the next release.
- L3 as root needs `sudo` or a container; the group test covers the same call.
- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` before each commit; then the GitHub
  run on Linux, macOS and Windows.

## Risk
Commit 2 changes how existing files are split; files on disk do not change by it. Commit 7 changes how files are moved
to the trash on Linux and Windows only through the updated library. PowerShell parsing is not touched.
