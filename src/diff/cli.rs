use clap::Parser;

/// Compare files or show git diffs.
#[derive(Parser, Debug, Clone)]
#[command(name = "diff", about = "Compare files or show git diffs")]
pub struct DiffArgs {
    /// First file to compare (or git revision)
    pub file1: Option<String>,

    /// Second file to compare (or git revision)
    pub file2: Option<String>,

    /// Show git diff (unstaged changes) instead of file comparison
    #[arg(short = 'g', long = "git")]
    pub git_mode: bool,

    /// Context lines for diff output
    #[arg(short = 'C', long = "context", default_value = "3", value_name = "NUM")]
    pub context: usize,

    /// Unified diff format (default)
    #[arg(long = "unified")]
    pub unified: bool,

    /// Side-by-side view
    #[arg(short = 's', long = "side-by-side")]
    pub side_by_side: bool,

    /// Color output: auto, always, never
    #[arg(long = "color", default_value = "auto", value_name = "WHEN")]
    pub color: String,

    /// Ignore whitespace changes
    #[arg(short = 'w', long = "ignore-whitespace")]
    pub ignore_whitespace: bool,
}
