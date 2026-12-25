//! Checks before the TUI opens: configured files that do not exist.

use anyhow::Result;

use crate::config::path_resolver::{expand_env_vars, expand_tilde};
use crate::model::profile::{load_shell_profile, ShellProfile};
use crate::model::Config;

/// Asks a yes/no question; the second argument is the default answer.
pub type Ask<'a> = dyn FnMut(&str, bool) -> Result<bool> + 'a;

/// Offer to create each configured file that is missing, or to remove it from the config
/// when that fails. `ask` takes a question and its default; without it (no terminal) the
/// missing files are only listed.
pub fn check_files(
    profile: &mut ShellProfile,
    config: &mut Config,
    shell_key: &str,
    mut ask: Option<&mut Ask>,
) -> Result<()> {
    let mut paths_to_remove: Vec<std::path::PathBuf> = Vec::new();

    for file in &mut profile.files {
        if !file.exists {
            println!("⚠ File not found: {}", file.path.display());
            let Some(ask) = ask.as_mut() else {
                continue;
            };
            if ask("  Create this file?", true)? {
                if let Some(parent) = file.path.parent() {
                    if let Err(e) = std::fs::create_dir_all(parent) {
                        eprintln!("  ✗ Failed to create directory {}: {}", parent.display(), e);
                        continue;
                    }
                }
                match std::fs::File::create(&file.path) {
                    Ok(_) => {
                        file.exists = true;
                        file.content = String::new();
                        file.disk = Some(Vec::new());
                        println!("  ✓ Created: {}", file.path.display());
                    }
                    Err(e) => {
                        eprintln!("  ✗ Failed to create: {}", e);
                        if ask("  Remove this path from config?", false)? {
                            paths_to_remove.push(file.path.clone());
                        }
                    }
                }
            }
        }
    }

    if !paths_to_remove.is_empty() {
        if let Some(files_config) = config.files.get_mut(shell_key) {
            files_config.paths.retain(|p| {
                let expanded = expand_env_vars(&expand_tilde(p));
                !paths_to_remove
                    .iter()
                    .any(|r| r == &std::path::PathBuf::from(&expanded))
            });
        }
        config.save()?;
        // Load again rather than filtering `files`: the tree holds indices into it
        *profile = load_shell_profile(config, profile.shell_type)?;
    }

    for file in &mut profile.files {
        file.refresh_writable();
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::profile::TreeNode;
    use crate::model::{FilesConfig, ShellType};
    use std::path::Path;

    const CREATE: &str = "  Create this file?";
    const REMOVE: &str = "  Remove this path from config?";

    fn config(dir: &Path, paths: &[&Path]) -> Config {
        let mut config = Config {
            source_path: dir.join("cfg/config.toml"),
            ..Config::default()
        };
        let paths = paths.iter().map(|p| p.display().to_string()).collect();
        config.files.insert("bash".into(), FilesConfig { paths });
        config.save().unwrap();
        config
    }

    fn load(config: &Config) -> ShellProfile {
        load_shell_profile(config, ShellType::Bash).unwrap()
    }

    /// Run the check with these answers; every question must be asked, in this order.
    fn check(profile: &mut ShellProfile, config: &mut Config, answers: &[(&str, bool)]) {
        let mut answers = answers.iter();
        let mut ask = |question: &str, default: bool| {
            let (expected, answer) = answers.next().expect("unexpected question");
            assert_eq!(question, *expected);
            assert_eq!(default, question == CREATE);
            Ok(*answer)
        };
        check_files(profile, config, "bash", Some(&mut ask)).unwrap();
        assert!(answers.next().is_none(), "a question was not asked");
    }

    /// Every row of the tree must point at a loaded file.
    fn assert_tree_matches(profile: &ShellProfile) {
        let mut indices: Vec<usize> = Vec::new();
        for node in &profile.tree {
            match node {
                TreeNode::File(fi) => indices.push(*fi),
                TreeNode::Dir(group) => indices.extend(&group.file_indices),
            }
        }
        indices.sort();
        assert_eq!(indices, (0..profile.files.len()).collect::<Vec<_>>());
    }

    #[test]
    fn without_a_terminal_nothing_changes() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");
        let mut config = config(dir.path(), &[&missing]);
        let mut profile = load(&config);
        check_files(&mut profile, &mut config, "bash", None).unwrap();
        assert!(!missing.exists());
        assert!(!profile.files[0].exists);
        assert_eq!(config.files["bash"].paths.len(), 1);
    }

    #[test]
    fn answer_no_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");
        let mut config = config(dir.path(), &[&missing]);
        let mut profile = load(&config);
        check(&mut profile, &mut config, &[(CREATE, false)]);
        assert!(!missing.exists());
        assert_eq!(config.files["bash"].paths.len(), 1);
    }

    #[test]
    fn creates_the_file_and_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        let here = dir.path().join("here");
        let deep = dir.path().join("x/y/deep");
        let mut config = config(dir.path(), &[&here, &deep]);
        let mut profile = load(&config);
        check(&mut profile, &mut config, &[(CREATE, true), (CREATE, true)]);
        for (file, path) in profile.files.iter().zip([&here, &deep]) {
            assert_eq!(std::fs::read(path).unwrap(), b"");
            assert!(file.exists && file.writable);
        }
    }

    /// `missing` cannot be created, because a folder takes its place after loading.
    fn with_blocked_file(dir: &Path) -> (std::path::PathBuf, Config, ShellProfile) {
        let missing = dir.join("missing");
        let group = dir.join("group");
        std::fs::create_dir(&group).unwrap();
        std::fs::write(group.join("a"), "alias a=1\n").unwrap();
        std::fs::write(group.join("b"), "alias b=1\n").unwrap();
        let config = config(dir, &[&missing, &group]);
        let profile = load(&config);
        std::fs::create_dir(&missing).unwrap();
        (missing, config, profile)
    }

    #[test]
    fn a_file_that_cannot_be_created_can_stay_in_the_config() {
        let dir = tempfile::tempdir().unwrap();
        let (_, mut config, mut profile) = with_blocked_file(dir.path());
        check(
            &mut profile,
            &mut config,
            &[(CREATE, true), (REMOVE, false)],
        );
        assert_eq!(config.files["bash"].paths.len(), 2);
        assert_eq!(profile.files.len(), 3);
    }

    #[test]
    fn a_file_that_cannot_be_created_can_be_removed() {
        let dir = tempfile::tempdir().unwrap();
        let (missing, mut config, mut profile) = with_blocked_file(dir.path());
        // Another program adds a path while the question is open
        let other = dir.path().join("other");
        std::fs::write(&other, "alias o=1\n").unwrap();
        let mut theirs = config.clone();
        let paths = &mut theirs.files.get_mut("bash").unwrap().paths;
        paths.push(other.display().to_string());
        theirs.save().unwrap();

        check(&mut profile, &mut config, &[(CREATE, true), (REMOVE, true)]);

        let group = dir.path().join("group");
        let expected = [&group, &other].map(|p| p.display().to_string());
        assert_eq!(config.files["bash"].paths, expected);
        let names: Vec<_> = profile.files.iter().map(|f| f.path.clone()).collect();
        assert_eq!(names, [group.join("a"), group.join("b"), other]);
        assert!(!names.contains(&missing));
        assert_tree_matches(&profile);
    }
}
