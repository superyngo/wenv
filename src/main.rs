//! wenv - Shell Configuration File Manager

use anyhow::Result;
use clap::Parser;

use std::io::IsTerminal;

use wenv::cli::actions;
use wenv::cli::args::{Cli, SubCmd};
use wenv::i18n;
use wenv::model;
use wenv::model::profile::ShellProfile;
use wenv::tui::TuiApp;
use wenv::utils::shell_detect::get_shell_type;

fn startup_file_check(
    profile: &mut ShellProfile,
    config: &mut wenv::Config,
    shell_key: &str,
) -> Result<()> {
    let mut paths_to_remove: Vec<std::path::PathBuf> = Vec::new();
    let interactive = std::io::stdin().is_terminal();

    for file in &mut profile.files {
        if !file.exists {
            println!("⚠ File not found: {}", file.path.display());
            if !interactive {
                continue;
            }
            let create = dialoguer::Confirm::new()
                .with_prompt("  Create this file?")
                .default(true)
                .interact_opt()?
                .unwrap_or(false);

            if create {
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
                        let remove = dialoguer::Confirm::new()
                            .with_prompt("  Remove this path from config?")
                            .default(false)
                            .interact_opt()?
                            .unwrap_or(false);
                        if remove {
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
                let expanded = wenv::config::path_resolver::expand_env_vars(
                    &wenv::config::path_resolver::expand_tilde(p),
                );
                !paths_to_remove
                    .iter()
                    .any(|r| r == &std::path::PathBuf::from(&expanded))
            });
        }
        config.save()?;
        // Load again rather than filtering `files`: the tree holds indices into it
        *profile = model::profile::load_shell_profile(config, profile.shell_type)?;
    }

    for file in &mut profile.files {
        file.refresh_writable();
    }

    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Session-only override; runs before any thread or render state exists
    if cli.no_color {
        std::env::set_var("NO_COLOR", "1");
    }

    // Determine shell type (runtime decision, no config dependency)
    let shell_type = get_shell_type(cli.shell.map(|s| s.into()), None);

    // Load or create config (single location, or -c/--config override)
    let mut config =
        wenv::model::Config::resolve_or_create(shell_type.config_key(), cli.config.clone())?;

    // Early exit: open resolved wenv config in $EDITOR
    if matches!(cli.subcommand, Some(SubCmd::Config)) {
        wenv::tui::editor::editor_command(&config.source_path).status()?;
        return Ok(());
    }

    let shell_key = shell_type.config_key();

    // Ensure file list exists for this shell
    if !config.files.contains_key(shell_key) {
        wenv::config::ensure_shell_files(&mut config, shell_key)?;
    }

    // Built-in snippets unless a snippets.toml is found; abort if that file is broken.
    let snippets = match wenv::model::Snippets::resolve() {
        Ok(s) => s.for_shell(shell_key),
        Err(e) => {
            eprintln!("✗ {e}");
            std::process::exit(1);
        }
    };

    let language = cli
        .lang
        .clone()
        .unwrap_or_else(|| config.ui.language.clone());
    let messages = i18n::init_messages(&language);

    // Source mode: file selection menu
    let is_source = cli.source || cli.command.as_deref() == Some(".");
    if is_source {
        return actions::source::execute(&config, shell_type, messages);
    }

    // Load shell profile and launch TUI
    let mut profile = model::profile::load_shell_profile(&config, shell_type)?;
    startup_file_check(&mut profile, &mut config, shell_key)?;
    let load_errors: Vec<String> = profile
        .files
        .iter()
        .filter_map(|f| f.load_error.clone())
        .collect();
    let mut app = TuiApp::new(profile, messages, config, shell_key.to_string(), snippets)?;
    if !load_errors.is_empty() {
        app.message = Some(messages.fmt("msg_skipped_read_only", &[&load_errors.join("; ")]));
    }
    app.run()
}
