//! Durable file writes: temp file + rename, symlink-aware, with one backup per file

use anyhow::{Context, Result};

use std::io::Write;
use std::path::{Component, Path, PathBuf};

/// Path of the backup of `path` under `backup_dir`: the file's full path plus `.bak`.
/// Backups never sit beside the original, where a shell that loads a whole directory
/// would load them too.
pub fn backup_path(backup_dir: &Path, path: &Path) -> PathBuf {
    let mut out = backup_dir.to_path_buf();
    for part in path.components() {
        match part {
            Component::Normal(name) => out.push(name),
            // Windows drive or share: keep only characters valid in a folder name
            Component::Prefix(prefix) => out.push(
                prefix
                    .as_os_str()
                    .to_string_lossy()
                    .replace(|c: char| !c.is_alphanumeric(), ""),
            ),
            _ => {}
        }
    }
    let mut name = out.into_os_string();
    name.push(".bak");
    name.into()
}

/// Create `dir` and its parents, readable only by the owner: backups can hold secrets.
fn create_private_dir(dir: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(dir)
}

/// Atomically replace `path` with `bytes`.
///
/// Symlinks are resolved first so the link itself survives (stow/chezmoi setups), existing
/// owner, group and permissions are preserved where the system allows it, and the previous contents are copied to [`backup_path`] when
/// `backup_dir` is given. Falls back to a direct write when the directory is not writable.
pub fn atomic_write(path: &Path, bytes: &[u8], backup_dir: Option<&Path>) -> Result<()> {
    let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let existing = std::fs::metadata(&target).ok();

    if let (Some(dir), true) = (backup_dir, existing.is_some()) {
        let backup = backup_path(dir, &target);
        create_private_dir(backup.parent().unwrap_or(dir))
            .and_then(|_| std::fs::copy(&target, &backup))
            .with_context(|| format!("Failed to back up {}", target.display()))?;
    }

    let parent = match target.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    let tmp = tempfile::Builder::new()
        .prefix(".wenv-")
        .tempfile_in(parent);
    let mut tmp = match tmp {
        Ok(t) => t,
        Err(_) => {
            return std::fs::write(&target, bytes)
                .with_context(|| format!("Failed to write {}", target.display()));
        }
    };
    tmp.write_all(bytes)
        .and_then(|_| tmp.as_file().sync_all())
        .with_context(|| format!("Failed to write {}", target.display()))?;
    if let Some(meta) = existing {
        // Before the permissions, because changing the owner can reset them
        #[cfg(unix)]
        {
            use std::os::unix::fs::{chown, MetadataExt};
            chown(tmp.path(), None, Some(meta.gid())).ok();
            chown(tmp.path(), Some(meta.uid()), None).ok();
        }
        std::fs::set_permissions(tmp.path(), meta.permissions()).ok();
    }
    tmp.persist(&target)
        .map_err(|e| e.error)
        .with_context(|| format!("Failed to replace {}", target.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_atomic_write_creates_backup_and_replaces() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("rc");
        std::fs::write(&p, "old").unwrap();
        let backups = dir.path().join("backups");
        atomic_write(&p, b"new", Some(&backups)).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "new");
        let backup = backup_path(&backups, &p.canonicalize().unwrap());
        assert!(backup.starts_with(&backups));
        assert_eq!(std::fs::read_to_string(backup).unwrap(), "old");
        assert!(!dir.path().join("rc.bak").exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&backups).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700);
        }
    }

    #[test]
    fn test_atomic_write_new_file_no_backup() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("rc");
        let backups = dir.path().join("backups");
        atomic_write(&p, b"x", Some(&backups)).unwrap();
        assert!(!backups.exists());
    }

    #[cfg(unix)]
    #[test]
    fn test_atomic_write_keeps_group() {
        use std::os::unix::fs::{chown, MetadataExt};
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("rc");
        std::fs::write(&p, "old").unwrap();
        let usual = std::fs::metadata(&p).unwrap().gid();
        let output = std::process::Command::new("id").arg("-G").output().unwrap();
        let groups = String::from_utf8(output.stdout).unwrap();
        // Another group of the user; without one there is nothing to check
        let Some(other) = groups
            .split_whitespace()
            .filter_map(|id| id.parse().ok())
            .find(|id| *id != usual && chown(&p, None, Some(*id)).is_ok())
        else {
            return;
        };
        atomic_write(&p, b"new", None).unwrap();
        assert_eq!(std::fs::metadata(&p).unwrap().gid(), other);
    }

    #[cfg(unix)]
    #[test]
    fn test_atomic_write_keeps_symlink_and_mode() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real");
        let link = dir.path().join("link");
        std::fs::write(&real, "old").unwrap();
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        atomic_write(&link, b"new", None).unwrap();
        assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(std::fs::read_to_string(&real).unwrap(), "new");
        let mode = std::fs::metadata(&real).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
}
