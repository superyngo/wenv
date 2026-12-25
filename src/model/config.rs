//! Application configuration structures

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// A snippet template shown in the "new entry" picker
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snippet {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub template: Option<String>,
}

/// Main configuration structure (UI + file lists). Lives at a single user
/// location (`~/.config/wenv/config.toml`) or wherever `-c/--config` points.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(skip)]
    pub source_path: PathBuf,
    /// Where backups go; see [`Config::backup_dir`].
    #[serde(skip)]
    pub backup_dir: Option<PathBuf>,
    /// The path lists as last loaded or saved, to tell wenv's changes from those of
    /// other programs; see [`Config::save`].
    #[serde(skip)]
    pub saved_paths: HashMap<String, Vec<String>>,

    #[serde(default)]
    pub ui: UiConfig,
    #[serde(default)]
    pub files: HashMap<String, FilesConfig>,
}

/// Default snippets built into the program, used when no `snippets.toml` is found.
const EMBEDDED_SNIPPETS: &str = include_str!("../../Resources/snippets.toml");

/// Snippet templates for the "new entry" picker, from `Resources/snippets.toml`
/// or, without one, from the copy built into the program.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Snippets {
    #[serde(default)]
    pub snippets: HashMap<String, Vec<Snippet>>,
}

/// UI configuration options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    #[serde(default = "default_language")]
    pub language: String,
}

/// Files configuration for each shell type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilesConfig {
    pub paths: Vec<String>,
}

fn default_language() -> String {
    "en".to_string()
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            language: default_language(),
        }
    }
}

impl Config {
    /// The wenv configuration directory: `~/.config/wenv` on all platforms.
    /// Also used by i18n to locate `i18n/{lang}.toml`.
    pub fn config_dir() -> PathBuf {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("~"))
            .join(".config")
            .join("wenv")
    }

    /// The default configuration file path: `~/.config/wenv/config.toml`.
    pub fn config_path() -> PathBuf {
        Self::config_dir().join("config.toml")
    }

    /// Folder holding the previous version of every file wenv writes. Always
    /// `~/.config/wenv/backups` for a config from `resolve_or_create`; a config built
    /// by hand keeps its backups next to `source_path`.
    pub fn backup_dir(&self) -> PathBuf {
        self.backup_dir
            .clone()
            .unwrap_or_else(|| self.source_path.with_file_name("backups"))
    }

    /// Load the config from a single location, creating a default if missing.
    ///
    /// The location is `config_override` when `-c/--config` was given, otherwise
    /// the fixed `config_path()`. There is no multi-location search: the chosen
    /// path is authoritative for both reading and creation.
    pub fn resolve_or_create(
        shell_key: &str,
        config_override: Option<PathBuf>,
    ) -> anyhow::Result<Self> {
        let path = config_override.unwrap_or_else(Self::config_path);

        if path.exists() {
            let content = std::fs::read_to_string(&path)?;
            let mut cfg: Config = toml::from_str(&content)?;
            cfg.source_path = path;
            cfg.backup_dir = Some(Self::config_dir().join("backups"));
            cfg.saved_paths = cfg.path_lists();
            return Ok(cfg);
        }

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut cfg = Config::default();
        if let Some(paths) = crate::config::templates::default_paths(shell_key) {
            cfg.files
                .insert(shell_key.to_string(), crate::model::FilesConfig { paths });
        }
        cfg.source_path = path.clone();
        cfg.backup_dir = Some(Self::config_dir().join("backups"));
        let serialized = toml::to_string_pretty(&cfg)?;
        crate::utils::fs::atomic_write(&path, serialized.as_bytes(), None)?;
        cfg.saved_paths = cfg.path_lists();
        eprintln!("✓ Created default config at: {}", path.display());
        Ok(cfg)
    }

    fn path_lists(&self) -> HashMap<String, Vec<String>> {
        let lists = self.files.iter();
        lists.map(|(k, f)| (k.clone(), f.paths.clone())).collect()
    }

    /// Write the path lists wenv changed into the config file, keeping the rest of it as it
    /// is on disk. Paths another program added to a changed list since it was loaded stay,
    /// and are taken into `files`.
    /// A missing file is written in full; one that cannot be parsed is left alone.
    pub fn save(&mut self) -> anyhow::Result<()> {
        if let Some(parent) = self.source_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut changed = self.files.clone();
        let bytes = match std::fs::read(&self.source_path) {
            Ok(bytes) => {
                let (text, format) = crate::utils::text::TextFormat::decode(&bytes)?;
                let disk: Config = toml::from_str(&text)?;
                changed.retain(|shell, list| self.saved_paths.get(shell) != Some(&list.paths));
                for (shell, list) in &mut changed {
                    if let Some(on_disk) = disk.files.get(shell) {
                        let saved = self.saved_paths.get(shell).map_or(&[][..], Vec::as_slice);
                        keep_added_paths(&mut list.paths, saved, &on_disk.paths);
                    }
                }
                format.encode(&crate::config::paths_edit::update_paths(&text, &changed)?)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                toml::to_string_pretty(self)?.into_bytes()
            }
            Err(e) => return Err(e.into()),
        };
        crate::utils::fs::atomic_write(&self.source_path, &bytes, Some(&self.backup_dir()))?;
        self.files.extend(changed);
        self.saved_paths = self.path_lists();
        Ok(())
    }
}

/// Put the paths that are `on_disk` but were not there when the list was last `saved`
/// into `paths`, each after the path it follows on disk.
fn keep_added_paths(paths: &mut Vec<String>, saved: &[String], on_disk: &[String]) {
    for (i, path) in on_disk.iter().enumerate() {
        if saved.contains(path) || paths.contains(path) {
            continue;
        }
        let before = on_disk[..i].iter().rev();
        let at = before
            .filter_map(|p| paths.iter().position(|q| q == p))
            .next()
            .map_or(0, |at| at + 1);
        paths.insert(at, path.clone());
    }
}

impl Snippets {
    /// Candidate locations for a `snippets.toml` that replaces the built-in one, in priority order.
    /// Debug builds look in the in-repo `Resources/` first so `cargo run` works
    /// without any install step. Release builds rely on the binary-relative
    /// `Resources/` (matching the release archive layout) plus the documented
    /// install locations.
    fn search_paths() -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = Vec::new();

        #[cfg(debug_assertions)]
        v.push(PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/Resources/snippets.toml"
        )));

        if let Some(dir) = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        {
            v.push(dir.join("Resources").join("snippets.toml"));
        }

        #[cfg(not(target_os = "windows"))]
        {
            if let Some(h) = dirs::home_dir() {
                v.push(h.join(".wenget/apps/wenv/Resources/snippets.toml"));
                v.push(h.join(".local/bin/Resources/snippets.toml"));
            }
            v.push(PathBuf::from(
                "/opt/wenget/apps/wenv/Resources/snippets.toml",
            ));
            v.push(PathBuf::from("/usr/local/bin/Resources/snippets.toml"));
        }

        #[cfg(target_os = "windows")]
        {
            let env = |k: &str| std::env::var(k).ok().map(PathBuf::from);
            if let Some(p) = env("USERPROFILE") {
                v.push(p.join(".wenget/apps/wenv/Resources/snippets.toml"));
            }
            if let Some(p) = env("LOCALAPPDATA") {
                v.push(p.join("Programs/wenv/Resources/snippets.toml"));
            }
            if let Some(p) = env("ProgramW6432") {
                v.push(p.join("wenget/apps/wenv/Resources/snippets.toml"));
            }
            if let Some(p) = env("ProgramFiles") {
                v.push(p.join("gpinstall/Resources/snippets.toml"));
            }
        }

        v
    }

    /// Load the first `snippets.toml` found, or the built-in snippets. A file that
    /// exists but cannot be used is an error naming it.
    pub fn resolve() -> anyhow::Result<Self> {
        Self::load_from(&Self::search_paths())
    }

    fn load_from(candidates: &[PathBuf]) -> anyhow::Result<Self> {
        let Some(path) = candidates.iter().find(|p| p.exists()) else {
            return Ok(toml::from_str(EMBEDDED_SNIPPETS)?);
        };
        let load =
            || -> anyhow::Result<Self> { Ok(toml::from_str(&std::fs::read_to_string(path)?)?) };
        load().map_err(|e| anyhow::anyhow!("Cannot load snippets from {}: {e}", path.display()))
    }

    /// Snippets configured for the given shell, or an empty list.
    pub fn for_shell(&self, shell_key: &str) -> Vec<Snippet> {
        self.snippets.get(shell_key).cloned().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.ui.language, "en");
        assert!(config.files.is_empty());
    }

    #[test]
    fn test_snippets_built_in_without_a_file() {
        let snippets = Snippets::load_from(&[PathBuf::from("/nonexistent/snippets.toml")]).unwrap();
        for shell in ["bash", "zsh", "powershell"] {
            assert!(!snippets.for_shell(shell).is_empty(), "{shell}");
        }
    }

    #[test]
    fn test_snippets_file_wins_and_a_broken_one_is_named() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("snippets.toml");
        let paths = [path.clone()];

        std::fs::write(
            &path,
            "[[snippets.bash]]\nname = \"mine\"\ndescription = \"d\"\n",
        )
        .unwrap();
        let bash = Snippets::load_from(&paths).unwrap().for_shell("bash");
        assert_eq!(bash.len(), 1);
        assert_eq!(bash[0].name, "mine");

        std::fs::write(&path, "not toml [").unwrap();
        let error = Snippets::load_from(&paths).unwrap_err().to_string();
        assert!(error.contains(&path.display().to_string()), "{error}");
    }

    #[test]
    fn test_paths_added_on_disk_stay() {
        let merge = |mine: &str, saved: &str, disk: &str| {
            let list = |s: &str| s.chars().map(String::from).collect::<Vec<_>>();
            let mut paths = list(mine);
            keep_added_paths(&mut paths, &list(saved), &list(disk));
            paths.concat()
        };
        assert_eq!(merge("abm", "ab", "axb"), "axbm"); // add
        assert_eq!(merge("b", "ab", "axb"), "xb"); // remove the path before it
        assert_eq!(merge("ba", "ab", "axyb"), "baxy"); // reorder
        assert_eq!(merge("abm", "ab", "xab"), "xabm"); // first on disk
        assert_eq!(merge("abm", "ab", "abm"), "abm"); // added by both
        assert_eq!(merge("abm", "ab", "abmx"), "abmx");
        assert_eq!(merge("a", "ab", "ab"), "a"); // nothing added
        assert_eq!(merge("", "a", "ax"), "x");
    }

    #[test]
    fn test_config_serialization() {
        let config = Config::default();
        let toml_str = toml::to_string(&config).unwrap();
        let parsed: Config = toml::from_str(&toml_str).unwrap();
        assert_eq!(parsed.ui.language, config.ui.language);
    }
}
