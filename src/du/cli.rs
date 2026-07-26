//! CLI argument parsing for `blaze du`.
//!
//! Defines [`DuArgs`], a clap derive struct for all disk usage CLI flags.

use clap::Parser;

/// Display disk usage information.
#[derive(Parser, Debug, Clone)]
#[command(name = "du", about = "Disk usage analyzer")]
pub struct DuArgs {
    /// Path(s) to analyze (default: current directory)
    pub paths: Vec<String>,

    /// Include hidden files and directories
    #[arg(short = 'a', long = "all")]
    pub all: bool,

    /// Maximum depth to descend
    #[arg(short = 'd', long = "max-depth", value_name = "NUM")]
    pub max_depth: Option<usize>,

    /// Minimum depth to display
    #[arg(long = "min-depth", value_name = "NUM")]
    pub min_depth: Option<usize>,

    /// Only show files/dirs larger than this size (e.g. +1M, -500k)
    #[arg(short = 'S', long = "max-size", value_name = "SIZE")]
    pub max_size: Option<String>,

    /// Only show files/dirs larger than this size (e.g. +1M, -500k)
    #[arg(short = 's', long = "min-size", value_name = "SIZE")]
    pub min_size: Option<String>,

    /// Exclude files/directories matching a glob pattern (can be repeated)
    #[arg(short = 'E', long = "exclude", value_name = "PATTERN")]
    pub exclude: Vec<String>,

    /// Sort by: name, size (default: size)
    #[arg(long = "sort", default_value = "size", value_name = "COLUMN")]
    pub sort: String,

    /// Reverse sort order
    #[arg(short = 'r', long = "reverse")]
    pub reverse: bool,

    /// Tree view output (default)
    #[arg(long = "tree")]
    pub tree: bool,

    /// Show summary per top-level directory only
    #[arg(long = "summary")]
    pub summary: bool,

    /// Output as JSON
    #[arg(long = "json")]
    pub json: bool,

    /// Output as CSV
    #[arg(long = "csv")]
    pub csv: bool,

    /// Use SI units (1000, not 1024)
    #[arg(long = "si")]
    pub si: bool,

    /// Show apparent size instead of disk usage
    #[arg(long = "apparent-size")]
    pub apparent_size: bool,

    /// Don't show header row
    #[arg(long = "no-header")]
    pub no_header: bool,

    /// Limit the number of entries shown
    #[arg(short = 'L', long = "limit", value_name = "N")]
    pub limit: Option<usize>,

    /// Follow symbolic links
    #[arg(long = "follow")]
    pub follow: bool,

    /// Print the default config file path
    #[arg(long = "config-file")]
    pub config_file: bool,

    /// Print the config directory path
    #[arg(long = "config-dir")]
    pub config_dir: bool,
}
