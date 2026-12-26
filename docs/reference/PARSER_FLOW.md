# Parser Flow Overview

First find where each Entry ends, then build it. Both parsers read a file from top to bottom and collect
lines in a `PendingBlock` (`src/parser/pending.rs`). `BashParser` handles Bash and Zsh, `PowerShellParser`
handles PowerShell. No line is dropped: what no rule recognises becomes Code.

## Main loop

For each line (Bash: each statement, see below):

1. If an `active_block` is open, add the line to it and check whether it closes. A closed block becomes the
   `pending_entry`.
2. Otherwise find out what the line starts, in the order below.
3. A multi-line start opens an `active_block`. Anything else joins the `pending_entry` or replaces it.

| State | Holds |
|---|---|
| `active_block` | A multi-line structure that has not closed yet |
| `pending_entry` | The last Entry, which may still take in neighbouring lines |

How lines join the `pending_entry` is in [PENDING_STATE_MACHINE.md](PENDING_STATE_MACHINE.md).

A block still open at the end of the file is kept as Code, with a warning, so saving never loses it.

## Joined lines (Bash and Zsh)

`src/parser/bash/lines.rs` first joins the lines that belong together into one statement: quotes, `$(…)`,
`${…}`, backticks, heredocs, function bodies in parentheses, and lines ending in `\`. The steps below work on
statements, and braces, parentheses and keywords are counted without quoted text, heredoc bodies and
comments. A quote or heredoc that never closes joins nothing: its first line is read on its own.

The PowerShell parser has no such step; it works line by line.

## Order of detection

| | Bash and Zsh | PowerShell |
|---|---|---|
| 1 | Control block, unless the line starts a function | Control block, unless the line starts a function |
| 2 | — | Block comment: a line with only `<#` |
| 3 | Blank line | Blank line |
| 4 | Comment line | Comment line |
| 5 | Alias | Alias: `Set-Alias`, `New-Alias` |
| 6 | EnvVar: `export NAME=…` | EnvVar: `$env:NAME = …` |
| 7 | Source: `source …`, `. …` | Source: `. …`, then `Import-Module …`, `ipmo …` |
| 8 | Function: `f() {`, `function f {`, `() {` | Function: `function Name {` |
| 9 | Open `(`, as in `plugins=(` | `class Name`, then `enum Name {`: both Code |
| 10 | Open `{` that a later line closes: Code | ScriptBlock: `$name = {`, or a pipeline ending in `Cmdlet {` |
| 11 | Code | Code |

## Boundary types

`BoundaryType` says how an `active_block` ends.

| `BoundaryType` | Bash and Zsh | PowerShell | Ends when |
|---|---|---|---|
| `KeywordTracking` | `if`, `while`, `until`, `for`, `case`, `select` | `if`, `foreach`, `while`, `for`, `switch`, `try`, `do`, `else`, `elseif`, `catch`, `finally` | Depth is 0: `fi`, `done`, `esac`, or the closing `}` in PowerShell |
| `BraceCounting` | Function, `{ … }` | Function, class, enum, ScriptBlock | As many `}` as `{`; `<# … #>` inside is not counted in PowerShell |
| `ParenthesisCounting` | `name=( … )` | — | As many `)` as `(` |
| `QuoteCounting` | Alias or EnvVar whose single quote never closes as a statement | EnvVar here-string | Even number of `'`; in PowerShell a line with only `"@` or `'@` |
| `BlockComment` | — | `<#` | A line with only `#>` |
| `AdjacentMerging` | `pending_entry` | `pending_entry` | A line that does not join |
| `Complete` | Not used by the parsers | Not used by the parsers | At once |

In PowerShell, `} else {` closes one block and opens the next, so the depth stays the same, and a control
keyword may have its `{` on the next line.

## Files

| File | Purpose |
|------|---------|
| `src/parser/mod.rs` | `Parser` trait, `ParseEvent`, `get_parser` |
| `src/parser/pending.rs` | `PendingBlock`, `BoundaryType` and the merge rules |
| `src/parser/builders/mod.rs` | Counting braces and parentheses, removing quotes and comments |
| `src/parser/bash/mod.rs`, `src/parser/pwsh/mod.rs` | Main loop |
| `src/parser/bash/lines.rs` | Joins the lines of one statement |
| `src/parser/bash/parsers.rs`, `src/parser/pwsh/parsers.rs` | Recognising each Entry type |
| `src/parser/bash/control.rs`, `src/parser/pwsh/control.rs` | Control keywords and depth |
| `src/parser/bash/patterns.rs`, `src/parser/pwsh/patterns.rs` | Regex patterns |
