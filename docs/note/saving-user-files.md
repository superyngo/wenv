# Saving a user's files

What a program that edits the user's own files has to get right around saving: undo, and backups.

### 1. Whether a file has unsaved changes is worked out against the disk, never stored in the undo history

Each undo snapshot held the "unsaved" flag of its time. After edit, save, undo, the screen showed the old
value, the file did not count as changed, saving said there was nothing to save, and quitting did not ask.
After edit, save, an outside edit and undo, the next save erased the line added outside (audit H2). The
flag now comes from comparing the content with the bytes last read or written, and an outside change
clears the history (`c987278`).

Both were reproduced on the built program on macOS.

- Sent (2026-12-26) → wens-dev-principles: extend `files.save-contract` with undo after a save and after an outside change

### 2. A program does not keep its backup beside the original

Some folders are loaded whole, such as `~/.bashrc.d`. A `<name>.bak` in there is loaded too: an alias
deleted and saved in wenv was still defined in a new bash, and the backup showed up in wenv as a second
file (audit H5). Backups now go to the program's own folder, under the file's full path, in folders only
the owner can open, because they can hold secrets (`be1647a`).

Reproduced with bash on macOS. The path for Windows drives was not tried on a real Windows machine.

- Sent (2026-12-26) → wens-dev-principles: extend `files.save-contract` with where a program keeps backups

## Cases

- [2026-12-25 code audit](../audit/2026-12-25-code-audit.md): H2, H5
- [Data safety plan](../plan/2026-12-25-data-safety.md)
