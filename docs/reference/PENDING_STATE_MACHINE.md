# Pending Entry State Machine

How neighbouring lines join into one Entry: comments, blank lines, plain code, and the blank lines
after an alias or function. How multi-line blocks find their end is in [PARSER_FLOW.md](PARSER_FLOW.md).

The rules live in `src/parser/pending.rs` and are shared by `BashParser` (Bash and Zsh) and
`PowerShellParser`. The two differ only where a control block starts.

## State

`pending_entry: Option<PendingBlock>` holds the last Entry until the next line shows whether it grows.
Each new line either **joins** the pending block, or **flushes** it to the result and becomes the
pending block itself. The end of the file flushes what is left.

A pending block has a `MergeType`:

| `MergeType` | Holds |
|---|---|
| `Comment` | Comment lines, and blank lines after them |
| `BlankLines` | Only blank lines |
| `CodeWithBlanks` | Code, or a finished Alias, EnvVar, Source, Function, ScriptBlock or multi-line block, and blank lines after it |

Two more fields decide what may join:

- `has_absorbed_blanks`: a `Comment` or `CodeWithBlanks` block took in a blank line. Only further blank
  lines join it after that, apart from the control blocks below.
- `comment_count`: the number of comment lines in a `Comment` block, otherwise 0.

A comment **merges down** into the next line when it is exactly one line with no blank line after it
(`can_merge_down`). Two or more comment lines, or a comment followed by a blank line, stay a Comment.

## Transitions

"Flush" means: output the pending block, the new line becomes pending.

| Pending | Blank line | Comment line | Code line | Structured Entry |
|---|---|---|---|---|
| Nothing | Becomes pending | Becomes pending | Becomes pending | Becomes pending |
| One comment | Join | Join | Join, becomes Code | Join, keeps the type and name of the Entry |
| Several comments | Join | Join | Flush | Flush |
| Comments and blank lines | Join | Flush | Flush | Flush |
| Blank lines | Join | Flush | Flush | Flush |
| Code | Join | Flush | Join | Flush |
| Code and blank lines | Join | Flush | Flush | Flush |
| Structured Entry | Join | Flush | Flush | Flush |

- **Structured Entry** is an Alias, EnvVar, Source, Function or ScriptBlock. It becomes pending when it is
  complete, only to take in the blank lines after it.
- The first line of a multi-line block (`{`, `(`, here-string, class, enum) follows the Structured Entry
  column. When the block closes it becomes pending; if it is Code, code right after it joins.
- A control block that opens and closes on one line (`if a; then b; fi`, `if ($x) { y }`) is a code line.
- A PowerShell block comment (`<#` … `#>`) always flushes. When it closes it takes in blank lines, but it
  neither merges down nor joins other comments.

Functions: `handle_blank_line`, `handle_comment_line`, `handle_code_fallback`,
`commit_structured_entry` and `merge_pending_first_line`.

## Control blocks

When a line opens a control block that stays open, the pending block may become its first lines:

| Pending | Bash and Zsh | PowerShell |
|---|---|---|
| One comment | Join | Join |
| Any other comments, blank lines or code | Join | Flush |
| Structured Entry | Flush | Flush |

In PowerShell, a line that starts with `else`, `elseif`, `catch` or `finally` joins pending Code, also
across blank lines, so the whole statement stays one Entry.

A closed control block becomes pending Code: blank lines and code right after it join.

## Names

A Comment is named after its lines (`#L1-L3`), Code likewise (`L5-L7`), and a class or enum after itself.
The name is set when the block is output, so it covers the lines that joined later. Exception: a multi-line
`name=( … )` in Bash is named when it closes, before the blank lines after it join.

## Example

```bash
# Git aliases
# for daily use

alias gs='git status'
alias gd='git diff'

# Conditional setup

if [ -f ~/.local_config ]; then
    source ~/.local_config
fi

echo "done"
```

| Entry | Lines | Why |
|---|---|---|
| Comment `#L1-L3` | 1–3 | Two comment lines join, then the blank line; the alias flushes them |
| Alias `gs` | 4 | The next alias flushes it |
| Alias `gd` | 5–6 | Takes in the blank line |
| Code `L7-L12` | 7–12 | The comment and blank line join the `if` block, which takes in the blank line after `fi` |
| Code `L13` | 13 | The block before it already took in a blank line |

In PowerShell the comment and the blank line before an `if` block stay a separate Comment.
