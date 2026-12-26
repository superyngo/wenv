# Reference

Current behavior only. Superseded designs move to `../spec/`. No document here is machine-checked yet; the rule that
saving leaves unedited text unchanged is tested in `tests/roundtrip_tests.rs`.

| File | Summary |
|---|---|
| [glossary.md](glossary.md) | Resolved terminology — read first |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Module map, data model, editing, configuration files |
| [ENTRY_MODEL.md](ENTRY_MODEL.md) | `Entry` fields, raw `value` semantics, newline formats, parsing rules |
| [KEYMAP.md](KEYMAP.md) | TUI normal-mode key bindings |
| [PARSER_FLOW.md](PARSER_FLOW.md) | Parser boundary detection and pending-state overview |
| [PENDING_STATE_MACHINE.md](PENDING_STATE_MACHINE.md) | How neighbouring lines join into one Entry |
| [development.md](development.md) | Build, lint and test commands; code style; testing conventions |
