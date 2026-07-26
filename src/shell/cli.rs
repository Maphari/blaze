//! CLI argument parsing for `blaze shell`.
//!
//! The shell subcommand opens an interactive REPL where users can
//! run any blaze subcommand without prefixing with `cargo run --` or
//! typing the full `blaze` binary path each time.

use clap::Parser;

/// Interactive shell for blaze — run all features in a REPL session.
#[derive(Parser, Debug)]
pub struct ShellArgs {
    /// Optional script file to execute (runs non-interactively)
    pub script: Option<String>,

    /// Demo mode: walk through all features interactively
    #[arg(short = 'd', long = "demo")]
    pub demo: bool,

    /// Show debug information (parsed commands, timing)
    #[arg(long = "debug")]
    pub debug: bool,

    /// Disable colored output in the shell
    #[arg(long = "monochrome")]
    pub monochrome: bool,

    /// Number of history entries to keep (default: 1000)
    #[arg(long = "history-size", default_value = "1000")]
    pub history_size: usize,

    /// Custom prompt string (default: "blaze> ")
    #[arg(long = "prompt")]
    pub prompt: Option<String>,

    /// Show the config file path
    #[arg(long = "config-file")]
    pub config_file: bool,

    /// Show the config directory path
    #[arg(long = "config-dir")]
    pub config_dir: bool,
}
