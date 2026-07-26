//! Generate shell completion scripts for blaze.
//!
//! Run: `cargo run --example gen_completions [output_dir]`
//! Default output dir: `./completions/`

use clap::CommandFactory;
use clap_complete::{generate_to, Shell};
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "completions".to_string()),
    );
    std::fs::create_dir_all(&out_dir)?;

    // Generate completions for blaze (root command includes all subcommands)
    // Supported shells: bash, zsh, fish, powershell, elvish
    let shells = [
        Shell::Bash,
        Shell::Zsh,
        Shell::Fish,
        Shell::PowerShell,
        Shell::Elvish,
    ];

    for &shell in &shells {
        let mut cmd = blazetools::cli::Args::command();
        let path = generate_to(shell, &mut cmd, "blaze", &out_dir)?;
        println!("Generated: {}", path.display());
    }

    type SubcommandEntry = (&'static str, fn() -> clap::Command);

    // For zsh, also generate individual completion functions for each subcommand
    // for richer tab-completion of subcommand-specific flags
    let subcommands: Vec<SubcommandEntry> = vec![
        ("blaze-bench", blazetools::bench::cli::BenchArgs::command),
        ("blaze-diff", blazetools::diff::cli::DiffArgs::command),
        ("blaze-du", blazetools::du::cli::DuArgs::command),
        ("blaze-jq", blazetools::jq::cli::JqArgs::command),
        ("blaze-log", blazetools::log::cli::LogArgs::command),
        ("blaze-net", blazetools::net::cli::NetArgs::command),
        ("blaze-ps", blazetools::ps::cli::PsArgs::command),
        ("blaze-rename", blazetools::rename::cli::RenameArgs::command),
        ("blaze-serve", blazetools::serve::cli::ServeArgs::command),
        ("blaze-shell", blazetools::shell::cli::ShellArgs::command),
        ("blaze-stats", blazetools::stats::cli::StatsArgs::command),
        ("blaze-view", blazetools::viewer::cli::ViewArgs::command),
    ];

    for (name, cmd_fn) in &subcommands {
        let mut cmd = cmd_fn();
        let path = generate_to(Shell::Zsh, &mut cmd, *name, &out_dir)?;
        println!("Generated: {}", path.display());
    }

    Ok(())
}
