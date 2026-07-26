//! # Blaze
//!
//! A blazing-fast file search tool — a modern replacement for `find`.
//!
//! Walks directories with gitignore-awareness, supports regex, glob, and
//! plain-text pattern matching, smart case, size filtering, exclusion
//! patterns, command execution, and rich terminal output.
//!
//! ## Architecture
//!
//! | Module | Responsibility |
//! |--------|---------------|
//! | [`cli`] | CLI argument parsing (including shell completions) |
//! | [`config`] | Runtime configuration from CLI args |
//! | [`models`] | Core data types (`FileType`, `Pattern`, `SearchMode`, `SizeFilter`, `MatchedFile`) |
//! | [`walker`] | File-system traversal, filtering, sorting, execution |
//! | [`stats`] | Code statistics (CLI, tokei, COCOMO, Git insights) |
//! | [`jq`] | JSON processor (jq-compatible) |
//! | [`formatter`] | Terminal output rendering |

pub mod bench;
pub mod cli;
pub mod config;
pub mod diff;
pub mod du;
pub mod formatter;
pub mod jq;
pub mod log;
pub mod models;
pub mod net;
pub mod ps;
pub mod rename;
pub mod serve;
pub mod shell;
pub mod stats;
pub mod viewer;
pub mod walker;

use anyhow::Result;
use clap::CommandFactory;
use clap_complete::{generate, Shell};

use crate::cli::{Args, Commands};
use crate::config::Config;
use crate::formatter::Formatter;
use crate::walker::{collect_files, exec_batch, exec_per_result, sort_results, truncate_results};

/// Run blaze with arguments parsed from the environment.
///
/// This is the main entry point, called from [`main`](fn.main.html).
///
/// # Errors
///
/// Returns an error if argument parsing fails, configuration is invalid,
/// or if there are I/O errors during file traversal or output.
pub fn run() -> Result<()> {
    let args = Args::parse_from_env();

    // Dispatch to subcommand if present
    if let Some(cmd) = args.command {
        return match cmd {
            Commands::Bench(bench_args) => crate::bench::run_with_args(bench_args),
            Commands::Diff(diff_args) => crate::diff::run_with_args(diff_args),
            Commands::Du(du_args) => crate::du::run_with_args(du_args),
            Commands::Jq(jq_args) => crate::jq::run_with_args(jq_args),
            Commands::Log(log_args) => crate::log::run_with_args(log_args),
            Commands::Net(net_args) => crate::net::run_with_args(net_args),
            Commands::Ps(ps_args) => crate::ps::run_with_args(ps_args),
            Commands::Rename(rename_args) => crate::rename::run_with_args(rename_args),
            Commands::Serve(serve_args) => crate::serve::run_with_args(serve_args),
            Commands::Shell(shell_args) => crate::shell::run_with_args(shell_args),
            Commands::Stats(stats_args) => crate::stats::run_with_args(stats_args),
            Commands::View(view_args) => crate::viewer::run_with_args(view_args),
        };
    }

    // Handle --generate-completions
    if let Some(shell_str) = &args.generate_completions {
        return generate_completions(shell_str);
    }

    let config = Config::from_args(&args)?;

    let mut results = collect_files(&config)?;
    sort_results(&mut results, config.sort_by_modified);

    // Truncate if max-results is set
    if let Some(max) = config.max_results {
        truncate_results(&mut results, max);
    }

    let count = results.len();

    // Handle exec modes
    if let Some(ref template) = config.exec_template {
        return exec_per_result(template, &results);
    }

    if let Some(ref template) = config.exec_batch_template {
        return exec_batch(template, &results);
    }

    // Quiet mode: just report count via stderr (no stdout output)
    if config.quiet {
        if count > 0 {
            eprintln!("{} file{} found", count, if count == 1 { "" } else { "s" });
        }
        return Ok(());
    }

    // Normal output
    let formatter = Formatter::new(&config);
    formatter.print_all(&results)?;

    Ok(())
}

/// Run blaze search with already-parsed Args (called from interactive shell).
pub fn run_from_shell(args: crate::cli::Args) -> Result<()> {
    use crate::config::Config;
    use crate::formatter::Formatter;
    use crate::walker::{collect_files, sort_results, truncate_results};

    let config = Config::from_args(&args)?;
    let mut results = collect_files(&config)?;
    sort_results(&mut results, config.sort_by_modified);

    if let Some(max) = config.max_results {
        truncate_results(&mut results, max);
    }

    let count = results.len();

    // Handle exec modes
    if let Some(ref template) = config.exec_template {
        return crate::walker::exec_per_result(template, &results);
    }
    if let Some(ref template) = config.exec_batch_template {
        return crate::walker::exec_batch(template, &results);
    }

    if config.quiet {
        if count > 0 {
            eprintln!("{} file{} found", count, if count == 1 { "" } else { "s" });
        }
        return Ok(());
    }

    let formatter = Formatter::new(&config);
    formatter.print_all(&results)?;
    Ok(())
}

/// Generate and print a shell completion script to stdout.
pub fn generate_completions(shell_str: &str) -> Result<()> {
    let shell = match shell_str.to_lowercase().as_str() {
        "bash" => Shell::Bash,
        "zsh" => Shell::Zsh,
        "fish" => Shell::Fish,
        "powershell" | "ps" | "powershell.exe" => Shell::PowerShell,
        "elvish" => Shell::Elvish,
        _ => anyhow::bail!(
            "Unknown shell '{}'. Supported: bash, zsh, fish, powershell, elvish",
            shell_str
        ),
    };

    let mut cmd = Args::command();
    let bin_name = "blaze";
    generate(shell, &mut cmd, bin_name, &mut std::io::stdout());
    Ok(())
}
