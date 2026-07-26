use clap::Parser;

/// Batch rename files.
#[derive(Parser, Debug, Clone)]
#[command(name = "rename", about = "Batch rename files")]
pub struct RenameArgs {
    /// Search pattern (regex or literal)
    pub pattern: String,

    /// Replacement string (use $1, $2 etc. for regex groups)
    pub replacement: String,

    /// Files to rename (optional; defaults to current directory)
    pub files: Vec<String>,

    /// Dry run — show what would be renamed without doing it
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,

    /// Treat pattern as regex (default: literal)
    #[arg(short = 'r', long = "regex")]
    pub regex: bool,

    /// Recursive — scan subdirectories
    #[arg(short = 'R', long = "recursive")]
    pub recursive: bool,

    /// Force rename even if target exists
    #[arg(short = 'f', long = "force")]
    pub force: bool,
}
