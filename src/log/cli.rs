use clap::Parser;

/// Watch and filter log files.
#[derive(Parser, Debug, Clone)]
#[command(name = "log", about = "Log watcher and filter")]
pub struct LogArgs {
    /// File(s) to watch or search
    pub files: Vec<String>,

    /// Follow mode (like tail -f)
    #[arg(short = 'f', long = "follow")]
    pub follow: bool,

    /// Number of tail lines to show initially
    #[arg(short = 'n', long = "tail", default_value = "20", value_name = "N")]
    pub tail: usize,

    /// Filter pattern (case-insensitive substring match)
    #[arg(short = 'F', long = "filter", value_name = "PATTERN")]
    pub filter: Option<String>,

    /// Highlight filter matches in color
    #[arg(short = 'H', long = "highlight")]
    pub highlight: bool,

    /// Invert match (show lines NOT matching filter)
    #[arg(short = 'v', long = "invert-match")]
    pub invert_match: bool,

    /// Output format: text, json, csv
    #[arg(long = "output", default_value = "text", value_name = "FORMAT")]
    pub output: String,
}
