//! CLI argument parsing for blaze.
//!
//! Uses `clap` derive macros to define the command-line interface.
//! Designed to be compatible with `fd` where possible.

use clap::{Parser, Subcommand};

use crate::bench::BenchArgs;
use crate::diff::DiffArgs;
use crate::du::DuArgs;
use crate::jq::JqArgs;
use crate::log::LogArgs;
use crate::net::NetArgs;
use crate::ps::PsArgs;
use crate::rename::RenameArgs;
use crate::serve::ServeArgs;
use crate::shell::cli::ShellArgs;

use crate::stats::StatsArgs;
use crate::viewer::ViewArgs;

/// Blazing-fast file search tool — a modern replacement for find.
#[derive(Parser, Debug)]
#[command(name = "blaze", about = "Blazing-fast file search tool", version)]
#[command(args_conflicts_with_subcommands = true)]
#[command(after_help = concat!(
    "Subcommands:\n",
    "  blaze bench -- <cmd>          # Benchmark command execution\n",
    "  blaze diff <file1> <file2>    # Compare files\n",
    "  blaze du <path>               # Disk usage analyzer\n",
    "  blaze jq <filter>             # JSON processor (jq-compatible)\n",
    "  blaze log <file>              # Log watcher\n",
    "  blaze net <scan|dns|ping>     # Network tools\n",
    "  blaze ps                      # Process viewer\n",
    "  blaze rename <p> <r> [files]  # Batch rename files\n",
    "  blaze serve                   # HTTP file server\n",
    "  blaze stats                   # Code statistics\n",
    "  blaze view <file>             # File viewer\n",
    "\n",
    "Examples:\n",
    "  blaze                          # List all files in current directory\n",
    "  blaze 'pattern'                # Regex search for pattern\n",
    "  blaze -g '*.rs'                # Glob: all Rust files\n",
    "  blaze -F 'exact string'        # Fixed-string search\n",
    "  blaze -t d src                 # Find directories under src/\n",
    "  blaze -e rs,ts -H              # .rs and .ts files, including hidden\n",
    "  blaze -s README                # Case-sensitive search\n",
    "  blaze -S +1M                   # Files larger than 1 MB\n",
    "  blaze -E '*.log'               # Exclude log files\n",
    "  blaze -x vim {}                # Open each result in vim\n",
    "  blaze -X rm {}                 # Batch delete all results\n"
))]
pub struct Args {
    /// Subcommand to run (default: file search)
    #[command(subcommand)]
    pub command: Option<Commands>,

    // ─── Positional args (only when no subcommand is used) ─────────────
    /// Search pattern (regex, glob, or plain text depending on mode)
    pub pattern: Option<String>,

    /// Root directory to search
    pub path: Option<String>,

    // ─── Search mode ─────────────────────────────────────────────────────
    /// Glob-based search (default: regex)
    #[arg(short = 'g', long = "glob")]
    pub glob: bool,

    /// Treat pattern as a literal string
    #[arg(short = 'F', long = "fixed-strings")]
    pub fixed_strings: bool,

    /// Force regex mode (default for non-glob, non-fixed)
    #[arg(short = 'r', long = "regex")]
    pub regex: bool,

    // ─── Path matching ───────────────────────────────────────────────────
    /// Perform a search on the full path (not just basename)
    #[arg(short = 'p', long = "full-path")]
    pub full_path: bool,

    // ─── Filtering ───────────────────────────────────────────────────────
    /// Filter by type: f(ile), d(irectory), l(symlink), x(executable), e(mpty), s(ocket), p(ipe), c(har-device), b(lock-device)
    #[arg(short = 't', long = "type", value_name = "TYPE")]
    pub file_type: Option<String>,

    /// Filter by file extension(s) (comma-separated)
    #[arg(short = 'e', long = "extension", value_name = "EXT")]
    pub extension: Option<String>,

    /// Filter by file size (e.g. +1M, -500k, 100b)
    #[arg(short = 'S', long = "size", value_name = "SIZE")]
    pub size: Option<String>,

    /// Filter by modification time (newer than, e.g. 1h, 2d, 2024-01-01)
    #[arg(long = "changed-within", value_name = "DATE")]
    pub changed_within: Option<String>,

    /// Filter by modification time (older than, e.g. 1h, 2d, 2024-01-01)
    #[arg(long = "changed-before", value_name = "DATE")]
    pub changed_before: Option<String>,

    /// Exclude files/directories matching a glob pattern (can be repeated)
    #[arg(short = 'E', long = "exclude", value_name = "PATTERN")]
    pub exclude: Vec<String>,

    // ─── Case sensitivity ────────────────────────────────────────────────
    /// Case-sensitive search (default: smart case)
    #[arg(short = 's', long = "case-sensitive")]
    pub case_sensitive: bool,

    /// Ignore case (default: smart case)
    #[arg(short = 'i', long = "ignore-case")]
    pub ignore_case: bool,

    // ─── Hidden / ignored files ──────────────────────────────────────────
    /// Include hidden files and directories
    #[arg(short = 'H', long = "hidden")]
    pub hidden: bool,

    /// Do not respect .gitignore
    #[arg(short = 'n', long = "no-ignore")]
    pub no_ignore: bool,

    /// Do not respect .gitignore (VCS only)
    #[arg(long = "no-ignore-vcs")]
    pub no_ignore_vcs: bool,

    /// Shorthand for --hidden --no-ignore
    #[arg(short = 'u', long = "unrestricted")]
    pub unrestricted: bool,

    // ─── Symlinks ────────────────────────────────────────────────────────
    /// Follow symbolic links
    #[arg(long = "follow")]
    pub follow: bool,

    // ─── Output ──────────────────────────────────────────────────────────
    /// Show absolute file paths instead of relative
    #[arg(short = 'a', long = "absolute-path")]
    pub absolute_path: bool,

    /// Simple list output (one result per line)
    #[arg(short = 'l', long = "list")]
    pub list: bool,

    /// Print results with details (size, date, permissions)
    #[arg(short = 'L', long = "long")]
    pub long: bool,

    /// Separate results by NUL character
    #[arg(short = '0', long = "print0")]
    pub print0: bool,

    /// When to use color: auto, always, never (default: auto)
    #[arg(long = "color", default_value = "auto", value_name = "WHEN")]
    pub color: String,

    // ─── Sorting ─────────────────────────────────────────────────────────
    /// Sort results by modification time (newest first)
    #[arg(short = 'm', long = "modified")]
    pub sort_by_modified: bool,

    // ─── Limits ──────────────────────────────────────────────────────────
    /// Maximum search depth (default: unlimited)
    #[arg(short = 'd', long = "max-depth", value_name = "NUM")]
    pub max_depth: Option<usize>,

    /// Minimum search depth
    #[arg(long = "min-depth", value_name = "NUM")]
    pub min_depth: Option<usize>,

    /// Limit number of search results
    #[arg(long = "max-results", value_name = "NUM")]
    pub max_results: Option<usize>,

    /// Number of threads to use
    #[arg(short = 'j', long = "threads", value_name = "NUM")]
    pub threads: Option<usize>,

    // ─── Filesystems ─────────────────────────────────────────────────────
    /// Do not descend into different file systems
    #[arg(long = "one-file-system")]
    pub one_file_system: bool,

    // ─── Misc ────────────────────────────────────────────────────────────
    /// Only show search results count, suppress normal output
    #[arg(short = 'q', long = "quiet")]
    pub quiet: bool,

    /// Display filesystem errors
    #[arg(long = "show-errors")]
    pub show_errors: bool,

    // ─── Execution ──────────────────────────────────────────────────────
    /// Execute command for each search result (placeholders: {}, {/}, {//}, {.}, {/.})
    #[arg(short = 'x', long = "exec", value_name = "CMD", num_args = 1..)]
    pub exec: Vec<String>,

    /// Execute command once with all search results as arguments
    #[arg(short = 'X', long = "exec-batch", value_name = "CMD", num_args = 1..)]
    pub exec_batch: Vec<String>,

    /// Generate shell completion script (bash, zsh, fish, powershell, elvish)
    #[arg(long = "generate-completions", value_name = "SHELL")]
    pub generate_completions: Option<String>,
}

/// Subcommands for `blaze`.
#[derive(Subcommand, Debug)]
#[allow(clippy::large_enum_variant)]
pub enum Commands {
    /// Benchmark command execution
    #[command(name = "bench", about = "Benchmark command execution")]
    Bench(BenchArgs),

    /// Compare files or show git diffs
    #[command(name = "diff", about = "Compare files or show git diffs")]
    Diff(DiffArgs),

    /// Disk usage analyzer
    #[command(name = "du", about = "Analyze disk usage")]
    Du(DuArgs),

    /// JSON processor (jq-compatible)
    #[command(name = "jq", about = "Process JSON with jq filters")]
    Jq(JqArgs),

    /// Log watcher and filter
    #[command(name = "log", about = "Watch and filter log files")]
    Log(LogArgs),

    /// Network diagnostic tools
    #[command(name = "net", about = "Network diagnostic tools")]
    Net(NetArgs),

    /// Process viewer
    #[command(name = "ps", about = "Display system process information")]
    Ps(PsArgs),

    /// Batch rename files
    #[command(name = "rename", about = "Batch rename files")]
    Rename(RenameArgs),

    /// HTTP file server
    #[command(name = "serve", about = "Start an HTTP file server")]
    Serve(ServeArgs),

    /// Interactive shell
    #[command(name = "shell", about = "Interactive REPL for blaze features")]
    Shell(ShellArgs),

    /// Code statistics tool
    #[command(name = "stats", about = "Count lines of code per language")]
    Stats(StatsArgs),

    /// File viewer with syntax highlighting
    #[command(name = "view", about = "Display files with syntax highlighting")]
    View(ViewArgs),
}

impl Args {
    /// Parse CLI arguments from the process environment.
    pub fn parse_from_env() -> Self {
        <Self as Parser>::parse()
    }
}
