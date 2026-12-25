# Lines that belong together, and config changes by other programs
Status: Shipped (2026-12-25)

Closes backlog B17 (audit M5) and B23. Findings: [audit](../audit/2026-12-25-code-audit.md), [backlog](BACKLOG.md).
Both were reproduced on 2026-12-25 through the library, at `efeb763`.

## Commits

### 1. Text that spans lines stays in one entry (B17, Bash and Zsh)
**Cause:** the parser (`src/parser/bash/mod.rs`) looks at each line on its own. It follows an open single quote only
after `alias` and `export`, and by counting `'`. It does not follow double quotes, or heredocs anywhere. A `}` or `fi`
inside such text also ends the function or block around it.

**Fix:** a new `src/parser/bash/lines.rs` first joins the lines that belong together; the main loop then works on whole
statements. It follows single, double and `$'…'` quotes, `$(…)` inside quotes, heredocs (`<<`, `<<-`, quoted end words,
several on one line) and a `\` at the end of a line. Heredoc text is left out when braces, parentheses and keywords are counted.

**Safety rule:** if a quote or heredoc never closes, its lines are not joined and are read as today, so one misread
quote cannot swallow the rest of the file.

| Input | Now | Expected |
|---|---|---|
| `cat <<EOF`, `alias x=1`, `EOF` | alias `x` listed | one Code entry |
| Heredoc holding `}` in a function, or `fi` in an `if` | function or block ends early | one Function or Code entry |
| Heredoc holding `if you like` | rest of the file becomes one Code entry | later aliases listed |
| `export A="one`, `alias x=1`, `two"`; same with `alias a="…` | three entries | one EnvVar or Alias |
| `export A=$(cat <<EOF` … `)` | four lines split up | one EnvVar |
| `echo "one`, `alias x=1`, `two"`; same with `'` | alias `x` listed | one Code entry |
| `alias a='it'\''s`, `more'`, then `alias z=1` | `z` swallowed | two Alias entries |
| `export A=one\`, `two` | second line separate | one EnvVar |
| `<<<`, `$((1<<2))`, `'` in a comment, `"$(echo "it's")"`, an unclosed quote | read correctly | unchanged (guards) |

### 2. Function names with `-`, `.`, `:`, `+` and `@` (B17, Bash and Zsh)
**Cause:** the name patterns in `src/parser/bash/patterns.rs` allow only `\w+`.

**Fix:** widen them, for `my-fn() {`, `my-fn()` with `{` on the next line, and `function my-fn {`.
Expected: one Function entry named `my-fn`; an alias in its body is no longer listed.
Found while comparing: `my-fn() ( … )` was whole as Code and would be split once named, so a body in parentheses is followed too.

### 3. Paths added by another program survive (B23)
**Cause:** `Config::save` (`src/model/config.rs`) writes the lists loaded at start, **for every shell**. A wenv open for
Bash therefore also undoes a path that another wenv added for Zsh.

**Fix:** `Config` remembers each list as last loaded or saved.
- A shell whose list wenv did not change is not written.
- In a changed list, paths another program added stay, after the path they follow on disk.
- The added files appear in wenv after the change. Unsaved edits stay.

| Input | Expected |
|---|---|
| Another program adds a path; then add, remove or reorder in wenv | both changes on disk and in the list |
| Another wenv changes the Zsh list; then change the Bash list | Zsh list untouched |
| Saving fails | list in memory as before the change |

**Not covered:** a path another program *removed* from the list being changed comes back, as today. Dropping it could
discard unsaved edits of that file.

### 4. Docs: close the records after the GitHub run passes.

## Checks
- Each table row is a test that fails before the change, and rebuilds byte for byte.
- Old and new parsers compared on the real scripts on this Mac: every changed entry is explained, 0 rebuild failures.
  Each entry also goes through `bash -n` or `zsh -n`, which only reads it; no script may gain a broken entry.
- 300,000 random line sequences with quotes and heredocs: no panic, no rebuild mismatch.
- Built program: delete an alias next to a heredoc; change paths while `config.toml` changes outside.
- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` before each commit; then the GitHub run.

## Risk
Commit 1 changes how existing files are split. Files on disk do not change by it, but entries can become larger.
PowerShell is not touched.

## Result
Commits `3402fa7`, `5066f30`, `cbf1332`. 1,017 scripts compared: 123 split differently, 0 rebuild failures, no script
gained a broken entry; in those 123, entries that fail `bash -n` or `zsh -n` fell from 445 to 82. 300,000 random
inputs: no panic, no mismatch. Found on the way and left open: B24, B25.
