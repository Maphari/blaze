//! CLI argument parsing for `blaze jq`.
//!
//! Defines [`JqArgs`], a clap derive struct for all jq CLI flags.

use clap::Parser;

/// Process JSON with a jq-compatible filter.
#[derive(Parser, Debug, Clone)]
#[command(name = "jq", about = "JSON processor (jq-compatible)")]
pub struct JqArgs {
    /// jq filter expression (e.g. `.key`, `.foo.bar`, `.[]`)
    pub filter: String,

    /// Input JSON file(s) (default: stdin)
    pub files: Vec<String>,

    /// Raw output: print strings without JSON quoting
    #[arg(short = 'r', long = "raw-output")]
    pub raw_output: bool,

    /// Compact output: print each result on one line
    #[arg(short = 'c', long = "compact-output")]
    pub compact_output: bool,

    /// Slurp all input JSON values into an array and apply filter once
    #[arg(short = 's', long = "slurp")]
    pub slurp: bool,

    /// Null input: start with `null` instead of reading input (useful for constructing values)
    #[arg(short = 'n', long = "null-input")]
    pub null_input: bool,

    /// Monochrome output: no color
    #[arg(long = "monochrome")]
    pub monochrome: bool,
}
