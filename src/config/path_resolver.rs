//! Resolve config path patterns to concrete file paths

use std::sync::atomic::{AtomicBool, Ordering};

/// When set, resolver warnings are suppressed instead of written to stderr.
/// The TUI enables this while it owns the alternate screen so stray warning
/// lines can't corrupt the rendered buffer (see `TuiApp::run`).
static QUIET: AtomicBool = AtomicBool::new(false);

/// Suppress (`true`) or restore (`false`) resolver stderr warnings.
pub fn set_quiet(quiet: bool) {
    QUIET.store(quiet, Ordering::Relaxed);
}

/// Emit a resolver warning to stderr unless quiet mode is active.
macro_rules! resolver_warn {
    ($($arg:tt)*) => {
        if !QUIET.load(Ordering::Relaxed) {
            eprintln!($($arg)*);
        }
    };
}

pub fn expand_tilde(path: &str) -> String {
    if path.starts_with("~/") || path == "~" {
        if let Some(home) = dirs::home_dir() {
            return path.replacen("~", &home.to_string_lossy(), 1);
        }
    }
    path.to_string()
}

/// `$VAR` placeholder (compiled once).
pub(crate) static VAR_UNIX_RE: std::sync::LazyLock<regex::Regex> =
    std::sync::LazyLock::new(|| regex::Regex::new(r"\$([A-Za-z_][A-Za-z0-9_]*)").unwrap());
/// `%VAR%` placeholder (compiled once).
pub(crate) static VAR_WIN_RE: std::sync::LazyLock<regex::Regex> =
    std::sync::LazyLock::new(|| regex::Regex::new(r"%([A-Za-z_][A-Za-z0-9_]*)%").unwrap());

pub fn expand_env_vars(path: &str) -> String {
    // Unix-style $VAR expansion
    let expanded = VAR_UNIX_RE.replace_all(path, |cap: &regex::Captures| {
        std::env::var(&cap[1])
            .ok()
            .or_else(|| {
                (&cap[1] == "PROFILE")
                    .then(|| POWERSHELL_PROFILE.clone())
                    .flatten()
            })
            .unwrap_or_else(|| cap[0].to_string())
    });

    // Windows-style %VAR% expansion
    VAR_WIN_RE
        .replace_all(&expanded, |cap: &regex::Captures| {
            std::env::var(&cap[1]).unwrap_or_else(|_| cap[0].to_string())
        })
        .into_owned()
}

/// The `$PROFILE` path, asked once per run because starting PowerShell is slow.
static POWERSHELL_PROFILE: std::sync::LazyLock<Option<String>> =
    std::sync::LazyLock::new(query_powershell_profile);

/// Query PowerShell for the $PROFILE path when not available as env var.
/// Tries `pwsh` first (cross-platform), then `powershell` (Windows-only).
/// Forces UTF-8 output encoding so paths with non-ASCII characters are decoded correctly.
fn query_powershell_profile() -> Option<String> {
    for cmd in &["pwsh", "powershell"] {
        if let Ok(output) = std::process::Command::new(cmd)
            .args([
                "-NoProfile",
                "-Command",
                "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; Write-Output $PROFILE",
            ])
            .output()
        {
            if output.status.success() {
                let val = decode_utf8_strip_bom(&output.stdout).trim().to_string();
                if !val.is_empty() {
                    return Some(val);
                }
            }
        }
    }
    None
}

/// Decode bytes as UTF-8, stripping a leading BOM if present.
/// PowerShell on Windows sometimes emits a UTF-8 BOM when OutputEncoding is set to UTF-8.
fn decode_utf8_strip_bom(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    String::from_utf8_lossy(bytes).into_owned()
}

/// Returns true if the path string still contains unresolved `$VAR` or `%VAR%` placeholders.
pub(crate) fn has_unresolved_vars(path: &str) -> bool {
    VAR_UNIX_RE.is_match(path) || VAR_WIN_RE.is_match(path)
}

use std::fmt;

/// Result of resolving a single config pattern. Preserves the original
/// pattern string so the TUI can render meaningful labels and so removal
/// via `d` can match against the *raw* string the user wrote.
#[derive(Debug, Clone)]
pub enum ResolvedPattern {
    File {
        original: String,
        display: String,
        path: std::path::PathBuf,
        exists: bool,
    },
    Dir {
        original: String,
        display: String,
        /// Already alphabetized and binary-filtered.
        files: Vec<(std::path::PathBuf, bool)>,
    },
}

impl fmt::Display for ResolvedPattern {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ResolvedPattern::File { display, .. } => write!(f, "{}", display),
            ResolvedPattern::Dir { display, .. } => write!(f, "{}", display),
        }
    }
}

fn contains_var(pat: &str) -> bool {
    VAR_UNIX_RE.is_match(pat) || VAR_WIN_RE.is_match(pat)
}

pub fn tilde_collapse(expanded: &str) -> String {
    if let Some(home) = dirs::home_dir() {
        let home = home.to_string_lossy();
        if let Some(rest) = expanded.strip_prefix(home.trim_end_matches(std::path::is_separator)) {
            // `/home/wenx` is not inside `/home/wen`
            if rest.is_empty() || rest.starts_with(std::path::is_separator) {
                return format!("~{rest}");
            }
        }
    }
    expanded.to_string()
}

fn build_display(original: &str, expanded: &str) -> String {
    if contains_var(original) {
        format!("{} ({})", tilde_collapse(expanded), original)
    } else {
        tilde_collapse(expanded)
    }
}

/// Resolve a list of config patterns, preserving the originating string
/// for each. Replaces `resolve_paths()` callers should now use this.
/// Dedup of overlapping paths is performed across the full result set:
/// first occurrence (in input order) wins; later duplicates are dropped
/// silently from `Dir.files`, or the entire `File` is dropped, with an
/// eprintln warning naming both patterns.
pub fn resolve_patterns(patterns: &[String]) -> Vec<ResolvedPattern> {
    let mut out: Vec<ResolvedPattern> = Vec::new();
    let mut seen: std::collections::HashMap<std::path::PathBuf, String> =
        std::collections::HashMap::new();

    for original in patterns {
        let expanded = expand_env_vars(&expand_tilde(original));
        if expanded.trim().is_empty() {
            resolver_warn!(
                "⚠ Skipping config path (empty after expansion): {:?}",
                original
            );
            continue;
        }
        if has_unresolved_vars(&expanded) {
            resolver_warn!(
                "⚠ Skipping config path (unresolved variables): {:?} → {:?}",
                original,
                expanded
            );
            continue;
        }

        let display = build_display(original, &expanded);

        // Glob
        if expanded.contains('*') || expanded.contains('?') {
            let mut files: Vec<(std::path::PathBuf, bool)> = Vec::new();
            if let Ok(paths) = glob::glob(&expanded) {
                for entry in paths.flatten() {
                    if entry.is_file() && !crate::utils::path::is_likely_text(&entry) {
                        continue;
                    }
                    let exists = entry.exists();
                    if let Some(prev) = seen.get(&entry) {
                        resolver_warn!(
                            "⚠ Path {} already loaded from pattern {:?}; skipping duplicate from pattern {:?}",
                            entry.display(), prev, original
                        );
                        continue;
                    }
                    seen.insert(entry.clone(), original.clone());
                    files.push((entry, exists));
                }
            }
            files.sort_by(|a, b| a.0.cmp(&b.0));
            out.push(ResolvedPattern::Dir {
                original: original.clone(),
                display,
                files,
            });
            continue;
        }

        // Try metadata to classify file vs directory
        let path = std::path::PathBuf::from(&expanded);
        match std::fs::metadata(&path) {
            Ok(m) if m.is_dir() => {
                let mut files: Vec<(std::path::PathBuf, bool)> = Vec::new();
                if let Ok(rd) = std::fs::read_dir(&path) {
                    for entry in rd.flatten() {
                        let ep = entry.path();
                        if !ep.is_file() {
                            continue;
                        }
                        if !crate::utils::path::is_likely_text(&ep) {
                            continue;
                        }
                        if let Some(prev) = seen.get(&ep) {
                            resolver_warn!(
                                "⚠ Path {} already loaded from pattern {:?}; skipping duplicate from pattern {:?}",
                                ep.display(), prev, original
                            );
                            continue;
                        }
                        seen.insert(ep.clone(), original.clone());
                        files.push((ep, true));
                    }
                }
                files.sort_by(|a, b| a.0.cmp(&b.0));
                out.push(ResolvedPattern::Dir {
                    original: original.clone(),
                    display,
                    files,
                });
            }
            _ => {
                // File (existing or not)
                let exists = path.exists();
                if let Some(prev) = seen.get(&path) {
                    resolver_warn!(
                        "⚠ Path {} already loaded from pattern {:?}; skipping duplicate from pattern {:?}",
                        path.display(), prev, original
                    );
                    continue;
                }
                seen.insert(path.clone(), original.clone());
                out.push(ResolvedPattern::File {
                    original: original.clone(),
                    display,
                    path,
                    exists,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_variable_is_replaced_at_its_own_place() {
        std::env::set_var("WENV_T", "/x");
        std::env::set_var("WENV_TB", "/y");
        std::env::set_var("WENV_TV", "$WENV_T");
        for (path, expected) in [
            ("$WENV_T/$WENV_TB", "/x//y"),
            ("%WENV_T%/%WENV_TB%", "/x//y"),
            ("$WENV_T/$WENV_TNONE", "/x/$WENV_TNONE"),
            ("$WENV_TV/$WENV_T", "$WENV_T//x"),
        ] {
            assert_eq!(expand_env_vars(path), expected);
        }
    }

    #[test]
    fn tilde_stands_for_the_whole_home_folder_name() {
        let home = dirs::home_dir().unwrap().to_string_lossy().into_owned();
        let sep = std::path::MAIN_SEPARATOR;
        assert_eq!(tilde_collapse(&home), "~");
        assert_eq!(tilde_collapse(&format!("{home}{sep}f")), format!("~{sep}f"));
        let other = format!("{home}x{sep}f");
        assert_eq!(tilde_collapse(&other), other);
    }
}
