# wenv

A cross-platform Terminal User Interface (TUI) for managing multiple shell configuration files.

[![Crate](https://img.shields.io/crates/v/wenv.svg)](https://crates.io/crates/wenv)
[![API](https://docs.rs/wenv/badge.svg)](https://docs.rs/wenv)
![License](https://img.shields.io/crates/l/wenv.svg)

## Features

- 🌳 **Multi-file tree view** - Manage multiple .bashrc, .zshrc, PowerShell profiles in one interface
- ✏️ **External editor integration** - Edit entries with your `$EDITOR` (vim, nano, VS Code, etc.)
- 🔍 **Fuzzy search** - Filter entries across all files with real-time search
- ✂️ **Cross-file operations** - Cut, copy, paste entries between different configuration files  
- ↩️ **Undo support** - Undo any operation to restore previous state
- 📁 **Config-based file lists** - Define which files to manage in `~/.config/wenv/config.toml`
- 🎯 **Smart parsing** - Recognizes aliases, functions, environment variables, source statements
- 💾 **Safe editing** - Only saves changes when you confirm

## Installation

### With Wenget

```bash
wenget install wenv
```

### From Cargo

```bash
cargo install --git https://github.com/superyngo/wenv
```

### From Precompiled Binaries

Download the latest release for your platform from the [Releases](https://github.com/superyngo/wenv/releases) page.

### From Source

```bash
git clone https://github.com/superyngo/wenv.git
cd wenv
cargo build --release
```

## Usage

### Basic Commands

```bash
# Launch TUI (default mode)
wenv

# Launch TUI with file selection prompt
wenv .
wenv --source

# Force specific shell type
wenv --shell bash
wenv --shell zsh  
wenv --shell powershell

# Open configuration file in editor
wenv config
```

### TUI Key Bindings

Common keys: `j`/`k` navigate Entries, `Enter` expands a File or Group, `e` edits an Entry, `a` inserts an Entry, `n` adds a Pattern, `d` deletes, `c`/`x` copy/cut (Placement), `z`/`y` undo/redo, `/` filter, `w` save, `?` help, `q` quit. Full list, including text-input shortcuts: [docs/reference/KEYMAP.md](docs/reference/KEYMAP.md). Terms: [glossary](docs/reference/glossary.md).

Set the `NO_COLOR` environment variable, or pass `--no-color`, to run the TUI in monochrome (focus and selection degrade to reverse-video). `--lang <code>` (e.g. `zh-TW`) overrides `[ui] language` for one run.

Saving is safe by design: files are written to a temp file and renamed into place (symlinks are followed, permissions kept), the previous contents are kept as `~/.config/wenv/backups/<full path>.bak` (these can contain secrets; exclude the folder if you keep `~/.config` in git), and the file's encoding (UTF-8/UTF-16 BOM), line endings (LF/CRLF) and final newline are preserved. If another program changed a file while wenv was open, wenv asks before overwriting it. Files that cannot be read or are not valid text are shown read-only.

## Shell Support

### Bash/Zsh

Supports:
- Aliases: `alias ll='ls -la'`
- Functions: `greet() { echo hello $1; }`
- Environment variables: `export PATH="/usr/bin:$PATH"`
- Source statements: `source ~/.profile`

### PowerShell

Supports:
- Aliases: `Set-Alias ll Get-ChildItem`
- Functions: `function greet { Write-Host "Hello $args" }`
- Environment variables: `$env:PATH = "/usr/bin;$env:PATH"`
- Source statements: `. ~/.profile.ps1`

## Multi-File Operations

### Cross-File Copy / Cut (placement)

1. Select entries with `s` (or just point the cursor at one)
2. Press `c` (copy) or `x` (cut) — the sources are marked **blue** and you enter placement mode
3. Navigate to the target file/position — the drop point shows as a **green** box
4. While placing, press `c`/`x` to switch between copy and move (the status bar shows the current mode)
5. Press `v` or `Enter` to drop (`Esc` to cancel)
   - **copy** leaves the sources in place
   - **cut** removes the sources (net move)

Entries are automatically updated with the correct file_index.

### Undo System

- Press `z` to undo any operation (`y` to redo)
- Restores all files to their previous state
- Handles multi-file operations atomically

### Search & Filter

- Press `/` to enter search mode
- Type to filter entries across all expanded files
- Press `Enter` to go to first match
- Press `Esc` to clear filter

## Development

### Build Commands

```bash
cargo build              # Debug build
cargo build --release    # Release build
cargo check              # Fast syntax check
cargo test               # Run all tests
cargo test tui_logic_tests # Run TUI logic tests
cargo clippy             # Linting
cargo fmt                # Format code
```

### Testing

```bash
cargo test               # All tests
cargo test --lib         # Library tests only
cargo test --test integration # Integration tests
cargo test tui_logic_tests # TUI operations tests
```

Developer documentation starts at [CONTEXT.md](CONTEXT.md).

## Configuration

wenv keeps two distinct pieces of configuration:

### User config — `config.toml`

UI settings and the per-shell file lists live in a single fixed location:

```
~/.config/wenv/config.toml
```

A default is created from a template the first time it's missing. The path is the same whether you run via `cargo run` or the release binary. Use `-c, --config <PATH>` to point at an alternate file (read or created there). Run `wenv config` to open the resolved file in `$EDITOR`.

Adding, removing or reordering files in the TUI changes only the `paths` lists; your comments and layout stay. A comment on the same line as a path is removed with it, comment lines above it stay. Paths another program added to the file while wenv is open stay too.

### Snippets — `Resources/snippets.toml`

Snippet templates for the TUI "new entry" (`a`) picker are built into the program. To use your own, put a `snippets.toml` in one of the places below; it replaces the built-in ones. wenv stops with an error if that file is broken. Search order:

- **Development (`cargo run`)**: the in-repo `Resources/snippets.toml`.
- **Release binary**, in order:
  1. `<binary_dir>/Resources/snippets.toml` (primary — matches the release archive layout)
  2. `$HOME/.wenget/apps/wenv/Resources/snippets.toml`
  3. `$HOME/.local/bin/Resources/snippets.toml`
  4. `/opt/wenget/apps/wenv/Resources/snippets.toml`
  5. `/usr/local/bin/Resources/snippets.toml`

  (Windows uses the equivalent `%USERPROFILE%`, `%LOCALAPPDATA%`, `%ProgramW6432%`, and `%ProgramFiles%` locations.)

## Release tarball layout

Each release tarball unpacks to:

```
wenv-vX.Y.Z-<target>/
├── wenv (or wenv.exe)
└── Resources/
    └── snippets.toml
```

`config.toml` is **not** shipped — it is created in `~/.config/wenv/` on first run.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
