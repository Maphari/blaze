//! CLI argument parsing for `blaze stats`.
//!
//! Defines [`StatsArgs`], a clap derive struct for all stats CLI flags.

use std::path::PathBuf;

use clap::Parser;

/// Count lines of code, comments, and blanks per language.
#[derive(Parser, Debug, Clone)]
#[command(name = "stats", about = "Code statistics tool")]
pub struct StatsArgs {
    /// Directories/files to analyze (defaults to current directory)
    pub paths: Vec<PathBuf>,

    /// Filter by language(s) (comma-separated, e.g. "Rust,Python")
    #[arg(short = 't', long = "type", value_name = "LANGUAGES")]
    pub languages: Option<String>,

    /// Sort by: name, files, lines, code, comments, blanks (default: name)
    #[arg(
        short = 's',
        long = "sort",
        default_value = "name",
        value_name = "COLUMN"
    )]
    pub sort: String,

    /// Show per-file statistics
    #[arg(short = 'f', long = "files")]
    pub files: bool,

    /// Show COCOMO cost estimates (effort, duration, team size, cost)
    #[arg(long = "cocomo")]
    pub cocomo: bool,

    /// Output in JSON format
    #[arg(long = "json")]
    pub json: bool,

    /// Include hidden files
    #[arg(short = 'H', long = "hidden")]
    pub hidden: bool,

    /// Do not respect .gitignore
    #[arg(short = 'n', long = "no-ignore")]
    pub no_ignore: bool,

    /// Exclude patterns (e.g. "*.log", "vendor/")
    #[arg(short = 'E', long = "exclude", value_name = "PATTERN")]
    pub exclude: Vec<String>,

    /// Average salary per year (USD) for cost estimation (default: 120000)
    #[arg(long = "salary", default_value = "120000", value_name = "USD")]
    pub salary: u64,

    /// Show Git insights: author statistics and code churn
    #[arg(long = "git")]
    pub git: bool,

    /// List supported languages and their file extensions
    #[arg(long = "list-languages")]
    pub list_languages: bool,
}
