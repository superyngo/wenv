# Architecture

Module map and runtime behavior. Terms: [glossary.md](glossary.md). Entry data:
[ENTRY_MODEL.md](ENTRY_MODEL.md). Keys: [KEYMAP.md](KEYMAP.md).

## Data model (`src/model/profile.rs`)

- `ShellProfile { shell_type, files: Vec<ProfileFile>, tree: Vec<TreeNode> }` — `tree` orders
  top-level Files and Groups.
- `ProfileFile { path, entries, content, expanded, dirty, exists, writable, display_label }`.
- `DirGroup { source_pattern, display_label, file_indices, expanded }` — a Group.
- `ListItem::{DirHeader, FileHeader, Entry(file_index, entry_index)}` — TUI rows.

## Modules

Stack: Rust 2021; clap (CLI), ratatui/crossterm (TUI), anyhow (errors). Entry points `src/main.rs`,
`src/lib.rs` (re-exports the public API); integration tests in `tests/`.

- `parser/` — `Parser` trait; `BashParser`, `PwshParser`; shared `PendingBlock` in `pending.rs`.
- `formatter/` — `Formatter` trait; shell-specific file reconstruction.
- `config/` — path resolution (`path_resolver.rs`), PowerShell `cache.rs`, `templates.rs`.
- `model/` — `Entry`, `ShellType`, `ShellProfile`, `Config`, `Snippets`.
- `tui/` — `app/` (`mod.rs` state + `handle_action` dispatcher; `confirm`, `navigation`, `placement`, `text_input`, `external`, `profile_io`), `ui.rs`/`list.rs` (rendering), `keys.rs` (bindings, help),
  `operations.rs` (delete/placement/undo), `selection.rs`, `state.rs` (modes, `MoveState`,
  `InlineEditState`), `editor.rs` (`$EDITOR`, arguments honored), `search.rs` (fuzzy filter), `line_edit.rs` (kill/yank/word motion shared by all text inputs).
- `utils/` — path expansion, shell detection, string helpers; `text.rs` (`TextFormat`: encoding/BOM/CRLF/final-newline detect + replay), `fs.rs` (`atomic_write`: temp+rename, symlink-aware, backup under `~/.config/wenv/backups/`).
- `i18n/` — English and `zh-TW` embedded (missing keys fall back to English per key); external `~/.config/wenv/i18n/{lang}.toml`, chosen by `[ui] language`.

## Editing

- **Inline editor** (`AppMode::InlineEdit`): single-line Entries edit their whole raw `value`;
  commit re-parses via `apply_edited_value` → `replace_entry_with_parsed`. Horizontal overflow
  scrolling (`clamp_inline_scroll`) with a status-bar `col {caret}/{len}` hint.
- **`$EDITOR`** (`get_editor`): `$EDITOR`, else `vi` (`notepad` on Windows); temp file carries a
  shell extension; output is parsed back into Entries.
- **Placement** (`c`/`x`): see [glossary.md](glossary.md); switching to cut is rejected when a
  source File is read-only.
- **Undo/redo**: snapshots restore all Files; **save** writes all dirty Files.

## Shell detection

`--shell` flag, else `$SHELL`/`$0`. No config-based preference.

## Configuration

**`config.toml`** — single fixed location `~/.config/wenv/config.toml` on all platforms, created
from a template when missing, overridable with `-c, --config <PATH>`. Loaded by
`Config::resolve_or_create`. Sections: `[ui]` and `[files.<shell>] paths = [...]` (Patterns).
`Config::save` changes only the `paths` lists in the file on disk (`config::paths_edit`), so comments,
layout and unknown keys stay; a file that cannot be parsed is not overwritten. Only lists wenv changed since the last
load or save (`Config::saved_paths`) are written; paths another program added to such a list stay, but one it
removed comes back.

**`Resources/snippets.toml`** — snippets for the `a` menu, built into the program with
`include_str!`. `Snippets::resolve()` prefers a file from the in-repo copy (debug builds),
`<exe_dir>/Resources/`, then platform install locations; a broken file stops the start with an error
naming it. Format: `[[snippets.<shell>]]` with `name`, `description`, `template?`.

**`cache.toml`** — next to the resolved `config.toml`; stores detected `pwsh_profile` /
`powershell_profile` paths (`Cache::load_or_default`, `Cache::save`). Entries whose path no
longer exists are dropped on load.
