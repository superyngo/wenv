# Checking a parser

How to find wrong results in a parser that splits a file into pieces and writes them back.

### 1. A round trip proves that nothing is lost, not that the pieces are right

300,000 random inputs per shell came back byte for byte, while a one-line `if …; fi` swallowed the entries
below it (audit H7). Deleting or moving such a piece acts on the wrong lines. The check that shows it is the
format's own: run every piece from real files through a checker that only reads, here `bash -n` or `zsh -n`,
and compare the old and the new parser.

Over 1,017 real scripts, 123 were split differently after the change (`3402fa7`, `5066f30`). In those 123, the
pieces that failed the check fell from 445 to 82, no script gained one, and two more faults were found on the
way (B24, B25). Such a snapshot alone cannot show errors the old parser already made; the checker can.

A piece that passes can still be wrong, for example one that is too large. PowerShell was not checked this way.

- Sent (2026-12-26) → wens-dev-principles: extend `debug.snapshot-before-rule-change` with checking each piece by the format's own checker

## Cases

- [2026-12-25 code audit](../audit/2026-12-25-code-audit.md): H7, M5
- [Joined lines plan](../plan/2026-12-25-joined-lines-and-shared-config.md), Result
- [Backlog](../plan/BACKLOG.md): B24, B25
