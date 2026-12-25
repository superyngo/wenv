//! wenv - Shell Configuration File Manager

use anyhow::Result;
use clap::Parser;

use std::io::IsTerminal;

use wenv::cli::actions;
use wenv::cli::args::{Cli, SubCmd};
use wenv::cli::startup::check_files;
use wenv::i18n;
use wenv::model;
use wenv::tui::TuiApp;
use wenv::utils::shell_detect::get_shell_type;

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
    let mut ask = |question: &str, default: bool| -> Result<bool> {
        let answer = dialoguer::Confirm::new()
            .with_prompt(question)
            .default(default)
            .interact_opt()?;
        Ok(answer.unwrap_or(false))
    };
    let interactive = std::io::stdin().is_terminal();
    check_files(
        &mut profile,
        &mut config,
        shell_key,
        if interactive { Some(&mut ask) } else { None },
    )?;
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
