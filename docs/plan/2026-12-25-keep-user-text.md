# Keep the user's text: unsaved edits, comments above code, config comments
Status: In progress (approved 2026-12-25)

Closes backlog B21, B22 and B16 (audit M4). Findings: [audit](../audit/2026-12-25-code-audit.md), [backlog](BACKLOG.md).

## Commits

### 1. Reload keeps unsaved edits of a file that disappeared (B21)
**Cause:** `reload_profile` (`src/tui/app/profile_io.rs`) copies unsaved edits onto files it finds again. A folder or
glob group lists only files on disk, so a deleted one has no match and its edits are dropped. A file listed by its
own path is not affected.

**Fix:** after the copy, put each unmatched file with unsaved edits back into its group, if the group's pattern is
still in the config. It is marked as missing on disk and keeps its `disk` state, so saving asks before writing it
again (existing prompt). Until then it is locked, like any other missing file. The same applies when the whole folder is gone; saving then fails with the existing message
and the edits stay.

- `src/tui/app/confirm.rs`: moving a file to the trash in wenv, or removing its group, still drops its edits; those
  prompts already warn. The trash path clears the file's unsaved state before reloading.

| Input | Expected |
|---|---|
| Edit a file in a glob group, delete it outside, remove another file from the config | file and edits stay |
| Same with a folder pattern, and with the whole folder deleted | file and edits stay |
| Then save | asks first; on yes the file is written with the edits |
| Unedited file deleted outside | drops out, as today |
| Edited file moved to the trash in wenv; edited group removed | gone, as today |

### 2. A comment and plain code no longer merge into the entry below (B22)
**Cause:** `upgrade_to_code` (`src/parser/pending.rs`) turns the comment into Code but leaves `comment_count` at 1, so
`can_merge_down` still treats it as a lone comment. Bash, Zsh and PowerShell share this code.

**Fix:** reset the count in `upgrade_to_code`, and remove the two resets for one-line blocks in
`src/parser/{bash,pwsh}/mod.rs` that this replaces.

| Input | Expected |
|---|---|
| `# c`, `eval x`, then an alias, export, source, function or `plugins=(` | Code `L1-L2`, then the entry |
| `# c`, then an alias | one Alias entry (guard) |
| Bash: `# c`, `eval x`, then a multi-line `if` | one Code entry (guard) |
| PowerShell: `# c`, `x`, then a multi-line `if` | two Code entries, as without the comment |

Every sample must rebuild byte for byte, in both parsers.

Corrected while building it: the plan first expected one entry in PowerShell too. PowerShell joins only a lone
comment to a block, so the single entry came from this bug.

### 3. Config changes keep comments and layout (B16, audit M4)
**Cause:** `Config::save` (`src/model/config.rs`) writes the whole file again from memory.

**Fix:** read `config.toml`, change only the `paths` lists that differ, and write it back. Uses `toml_edit` 0.22,
already in the dependency tree through `toml`, as a direct dependency.

- A comment on the same line as a path belongs to that path: it moves and is removed with it.
- Comment lines above a path move with it, and stay when the path is removed.
- Everything else, including settings wenv does not know, stays as written. Windows line endings and a BOM are kept;
  `toml_edit` alone drops both.
- A missing file is written in full, as today.
- A `config.toml` that another program broke is no longer overwritten: the change is refused with an error, and the
  list in memory goes back to what it was, for remove and reorder as it already does for add.

| Input | Expected |
|---|---|
| Add, remove, reorder with comments above, beside and after paths | only the affected lines change |
| One-line and multi-line lists, with and without a final comma | still valid; same style |
| Unknown section and key; CRLF; BOM | unchanged |
| First use of a second shell | its section is added, the rest is unchanged |
| Broken file on disk | error shown, file and list unchanged |

## Checks
- Each new test for wrong behaviour is seen failing first.
- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` before every commit.
- Built program: repeat the B21 and B22 reproductions; add, remove and reorder on a commented `config.toml` and
  compare the file on disk.
- Commit 2: compare old and new parsers on real scripts; only entries of the B22 shape may change.
- After the push, the GitHub run on Linux, macOS and Windows.
- `CHANGELOG.md` and affected reference docs in each commit; backlog rows and this plan closed in a fourth, docs-only
  commit after the GitHub run, also pushed.

## Not included
- B23: a path added to `config.toml` by another program while wenv is open is still replaced by wenv's list.
- B17, B19, B20.
