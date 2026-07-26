//! CLI argument parsing for `blaze ps`.
//!
//! Defines [`PsArgs`], a clap derive struct for all process viewer CLI flags,
//! plus the [`ColumnSelection`] enum for dynamic column rendering.

use clap::Parser;

/// Display system process information.
#[derive(Parser, Debug, Clone)]
#[command(name = "ps", about = "Process viewer")]
pub struct PsArgs {
    /// Search keyword(s) — match against user and command (default: show all)
    pub keywords: Vec<String>,

    /// AND mode: all keywords must match (default: OR — any keyword matches)
    #[arg(long = "and")]
    pub and_mode: bool,

    /// Sort by column: pid, user, cpu, mem, state, time, name (default: cpu)
    #[arg(
        short = 's',
        long = "sort",
        default_value = "cpu",
        value_name = "COLUMN"
    )]
    pub sort: String,

    /// Reverse sort order
    #[arg(short = 'r', long = "reverse")]
    pub reverse_sort: bool,

    /// Show process tree (parent-child relationships)
    #[arg(short = 't', long = "tree")]
    pub tree: bool,

    /// Watch mode: refresh every N seconds (default: 2)
    #[arg(short = 'w', long = "watch", value_name = "SECONDS")]
    pub watch: Option<f32>,

    /// Show all columns (default: compact)
    #[arg(short = 'l', long = "long")]
    pub long: bool,

    /// Only show processes matching (comma-separated) PID(s)
    #[arg(short = 'p', long = "pid", value_name = "PIDS")]
    pub pids: Option<String>,

    /// Filter by user name (e.g. "root", "maphari")
    #[arg(short = 'U', long = "user", value_name = "USER")]
    pub user: Option<String>,

    /// Show system summary (total processes, CPU, memory)
    #[arg(short = 'S', long = "summary")]
    pub summary: bool,

    /// Custom columns to display (comma-separated).
    ///
    /// Available columns: pid, ppid, cpu, mem, thr, state, user, start, command
    /// Example: --columns pid,cpu,mem,state,command
    #[arg(
        short = 'o',
        long = "columns",
        value_name = "COLUMNS",
        value_delimiter = ','
    )]
    pub columns: Vec<String>,

    /// Don't show header row
    #[arg(long = "no-header")]
    pub no_header: bool,

    /// Limit the number of processes shown
    #[arg(long = "limit", value_name = "N")]
    pub limit: Option<usize>,

    /// List available column types and exit
    #[arg(long = "list-columns")]
    pub list_columns: bool,

    /// Print the default config file path
    #[arg(long = "config-file")]
    pub config_file: bool,

    /// Print the config directory path
    #[arg(long = "config-dir")]
    pub config_dir: bool,
}

// ─── Column Selection ────────────────────────────────────────────────────

/// A single column kind that can be displayed in the process table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColumnSelection {
    Pid,
    Ppid,
    Cpu,
    Mem,
    Thr,
    State,
    User,
    Start,
    Command,
}

impl ColumnSelection {
    /// Parse a column name from a string (case-insensitive).
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_lowercase().as_str() {
            "pid" => Some(Self::Pid),
            "ppid" => Some(Self::Ppid),
            "cpu" => Some(Self::Cpu),
            "mem" | "memory" => Some(Self::Mem),
            "thr" | "thread" | "threads" => Some(Self::Thr),
            "state" | "status" | "stat" => Some(Self::State),
            "user" | "uid" => Some(Self::User),
            "start" | "stime" | "time" => Some(Self::Start),
            "cmd" | "command" | "comm" | "args" => Some(Self::Command),
            _ => None,
        }
    }

    /// Short header label for this column.
    pub fn header(&self) -> &'static str {
        match self {
            Self::Pid => "PID",
            Self::Ppid => "PPID",
            Self::Cpu => "CPU%",
            Self::Mem => "MEM%",
            Self::Thr => "THR",
            Self::State => "STATE",
            Self::User => "USER",
            Self::Start => "START",
            Self::Command => "COMMAND",
        }
    }

    /// Fixed display width for this column (0 = flexible, for last column).
    pub fn width(&self) -> usize {
        match self {
            Self::Pid => 8,
            Self::Ppid => 8,
            Self::Cpu => 6,
            Self::Mem => 6,
            Self::Thr => 5,
            Self::State => 8,
            Self::User => 8,
            Self::Start => 12,
            Self::Command => 0, // flex: takes remaining width
        }
    }
}

/// Get the default set of columns based on whether long mode is active.
pub fn default_columns(long: bool) -> Vec<ColumnSelection> {
    if long {
        vec![
            ColumnSelection::Pid,
            ColumnSelection::Ppid,
            ColumnSelection::Cpu,
            ColumnSelection::Mem,
            ColumnSelection::Thr,
            ColumnSelection::State,
            ColumnSelection::User,
            ColumnSelection::Start,
            ColumnSelection::Command,
        ]
    } else {
        vec![
            ColumnSelection::Pid,
            ColumnSelection::Cpu,
            ColumnSelection::Mem,
            ColumnSelection::Thr,
            ColumnSelection::State,
            ColumnSelection::User,
            ColumnSelection::Command,
        ]
    }
}
