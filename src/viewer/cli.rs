//! CLI argument parsing for `blaze view`.
//!
//! Defines [`ViewArgs`] and [`parse_style`] for style component parsing.

use std::path::PathBuf;

use clap::Parser;

const STYLE_DEFAULT: &[&str] = &["numbers", "grid"];
const STYLE_FULL: &[&str] = &["numbers", "grid", "header", "changes"];

/// Parse a --style string like "numbers,grid,header,changes,snip"
pub fn parse_style(style_str: &str) -> Vec<String> {
    match style_str.to_lowercase().as_str() {
        "default" => STYLE_DEFAULT.iter().map(|s| s.to_string()).collect(),
        "full" => STYLE_FULL.iter().map(|s| s.to_string()).collect(),
        "plain" => vec![],
        "auto" => STYLE_DEFAULT.iter().map(|s| s.to_string()).collect(),
        _ => style_str
            .split(',')
            .map(|s| s.trim().to_lowercase())
            .collect(),
    }
}

/// A cat(1) clone with syntax highlighting and git integration.
#[derive(Parser, Debug, Clone)]
#[command(name = "view", about = "File viewer with syntax highlighting")]
pub struct ViewArgs {
    /// Files to display (use `-` for stdin)
    pub files: Vec<PathBuf>,

    /// Explicitly set the language for syntax highlighting
    #[arg(short = 'l', long = "language", value_name = "LANG")]
    pub language: Option<String>,

    /// Highlighting theme (see `--list-themes`)
    #[arg(short = 't', long = "theme", value_name = "THEME")]
    pub theme: Option<String>,

    /// Dark terminal theme
    #[arg(long = "theme-dark", value_name = "THEME")]
    pub theme_dark: Option<String>,

    /// Light terminal theme
    #[arg(long = "theme-light", value_name = "THEME")]
    pub theme_light: Option<String>,

    /// Which style components to show: numbers, grid, header, changes, snip (comma-sep)
    #[arg(long = "style", value_name = "COMPONENTS")]
    pub style: Option<String>,

    /// Only print lines from this range (e.g. `10:20`, `:30`, `40:`)
    #[arg(short = 'r', long = "line-range", value_name = "RANGE")]
    pub line_range: Option<String>,

    /// Disable line numbers (shorthand for --style=grid)
    #[arg(long = "no-line-numbers")]
    pub no_line_numbers: bool,

    /// Disable the grid / decorations
    #[arg(long = "plain")]
    pub plain: bool,

    /// Show all non-printable characters (like `cat -A`)
    #[arg(short = 'A', long = "show-all")]
    pub show_all: bool,

    /// When to use paging: auto, always, never (default: auto)
    #[arg(long = "paging", default_value = "auto", value_name = "WHEN")]
    pub paging: String,

    /// Specify pager command (default: less)
    #[arg(long = "pager", value_name = "CMD")]
    pub pager: Option<String>,

    /// When to use color: auto, always, never (default: auto)
    #[arg(long = "color", default_value = "auto", value_name = "WHEN")]
    pub color: String,

    /// Highlight line range (e.g. `5:10`, `3`, `7:`)
    #[arg(short = 'H', long = "highlight-line", value_name = "RANGE")]
    pub highlight_line: Option<String>,

    /// Custom filename to display (useful for stdin)
    #[arg(long = "file-name", value_name = "NAME")]
    pub file_name: Option<String>,

    /// Squeeze consecutive blank lines
    #[arg(short = 's', long = "squeeze-blank")]
    pub squeeze_blank: bool,

    /// How to handle binary files: no-printing, as-text
    #[arg(long = "binary", default_value = "no-printing", value_name = "MODE")]
    pub binary: String,

    /// Non-printable character notation: caret, unicode
    #[arg(
        long = "nonprintable-notation",
        default_value = "caret",
        value_name = "NOTATION"
    )]
    pub nonprintable_notation: String,

    /// Map a file extension/pattern to a syntax language (e.g. "*.py:Python")
    #[arg(long = "map-syntax", value_name = "PATTERN:SYNTAX")]
    pub map_syntax: Vec<String>,

    /// Only show lines added/modified/removed relative to git index
    #[arg(short = 'd', long = "diff")]
    pub diff: bool,

    /// Number of context lines to show around git changes
    #[arg(long = "diff-context", default_value = "3", value_name = "NUM")]
    pub diff_context: usize,

    /// Chop long lines instead of wrapping (shorthand for --wrap=never)
    #[arg(short = 'S', long = "chop-long-lines")]
    pub chop_long_lines: bool,

    /// List available highlighting themes
    #[arg(long = "list-themes")]
    pub list_themes: bool,

    /// List supported languages
    #[arg(long = "list-languages")]
    pub list_languages: bool,

    /// Tab width (spaces per tab)
    #[arg(long = "tabs", default_value = "4", value_name = "NUM")]
    pub tab_width: usize,

    /// Wrap lines (default: wrap)
    #[arg(long = "wrap", default_value = "auto", value_name = "WHEN")]
    pub wrap: String,

    /// Manage syntax highlighting cache (build, clear)
    #[arg(long = "cache", value_name = "ACTION")]
    pub cache: Option<String>,

    /// Show path to config file
    #[arg(long = "config-file")]
    pub config_file: bool,

    /// Show config directory
    #[arg(long = "config-dir")]
    pub config_dir: bool,

    /// Do not load config file
    #[arg(long = "no-config")]
    pub no_config: bool,
}
