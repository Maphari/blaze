//! Data models for the blaze file search tool.
//!
//! This module defines the core data types used throughout the application:
//! - [`FileType`] — distinguishes files, directories, symlinks, etc.
//! - [`MatchedFile`] — a search result with metadata
//! - [`Pattern`] — compiled search pattern (regex, glob, substring, fixed)
//! - [`SearchMode`] — how to interpret the pattern string
//! - [`ListStyle`] — output format variant
//! - [`SizeFilter`] — file size constraint

use globset::{GlobBuilder, GlobSet};
use regex::Regex;
use std::path::Path;

// ─── File Types ─────────────────────────────────────────────────────────────

/// The type of a filesystem entry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FileType {
    /// A regular file.
    File,
    /// A directory.
    Dir,
    /// A symbolic link.
    Symlink,
    /// An executable file.
    Executable,
    /// An empty file or directory.
    Empty,
    /// A socket.
    Socket,
    /// A named pipe (FIFO).
    Pipe,
    /// A character device.
    CharDevice,
    /// A block device.
    BlockDevice,
    /// Something else.
    Other,
}

impl FileType {
    /// Determine the [`FileType`] from a `ignore::DirEntry`.
    pub fn from_dir_entry(entry: &ignore::DirEntry) -> Self {
        if let Some(ft) = entry.file_type() {
            if ft.is_symlink() {
                return FileType::Symlink;
            }
            if ft.is_dir() {
                return FileType::Dir;
            }
            if ft.is_file() {
                // Check if executable
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if let Ok(meta) = entry.metadata() {
                        if meta.permissions().mode() & 0o111 != 0 {
                            return FileType::Executable;
                        }
                    }
                }
                return FileType::File;
            }
            // Check for other types via metadata
            #[cfg(unix)]
            if let Ok(meta) = entry.metadata() {
                use std::os::unix::fs::FileTypeExt;
                let unix_ft = meta.file_type();
                if unix_ft.is_socket() {
                    return FileType::Socket;
                }
                if unix_ft.is_fifo() {
                    return FileType::Pipe;
                }
                if unix_ft.is_char_device() {
                    return FileType::CharDevice;
                }
                if unix_ft.is_block_device() {
                    return FileType::BlockDevice;
                }
            }
        }
        FileType::Other
    }

    /// Unicode icon representing this file type.
    pub fn icon(&self) -> &'static str {
        match self {
            FileType::File => "\u{1f4c4}",        // 📄
            FileType::Dir => "\u{1f4c1}",         // 📁
            FileType::Symlink => "\u{1f517}",     // 🔗
            FileType::Executable => "\u{2699}",   // ⚙
            FileType::Empty => "\u{1f4ad}",       // 💭
            FileType::Socket => "\u{1f310}",      // 🌐
            FileType::Pipe => "\u{1f4e0}",        // 📠
            FileType::CharDevice => "\u{2328}",   // ⌨
            FileType::BlockDevice => "\u{1f4bd}", // 💽
            FileType::Other => "?",
        }
    }

    /// Parse a type character from fd-style syntax (`f`, `d`, `l`, `x`, `e`, `s`, `p`, `c`, `b`).
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            'f' | 'F' => Some(FileType::File),
            'd' | 'D' => Some(FileType::Dir),
            'l' | 'L' => Some(FileType::Symlink),
            'x' | 'X' => Some(FileType::Executable),
            'e' | 'E' => Some(FileType::Empty),
            's' | 'S' => Some(FileType::Socket),
            'p' | 'P' => Some(FileType::Pipe),
            'c' | 'C' => Some(FileType::CharDevice),
            'b' | 'B' => Some(FileType::BlockDevice),
            _ => None,
        }
    }

    /// ANSI color associated with this file type (for terminal output).
    pub fn color(&self) -> termcolor::Color {
        match self {
            FileType::File => termcolor::Color::White,
            FileType::Dir => termcolor::Color::Cyan,
            FileType::Symlink => termcolor::Color::Magenta,
            FileType::Executable => termcolor::Color::Green,
            FileType::Empty => termcolor::Color::Yellow,
            FileType::Socket => termcolor::Color::Red,
            FileType::Pipe => termcolor::Color::Yellow,
            FileType::CharDevice => termcolor::Color::Blue,
            FileType::BlockDevice => termcolor::Color::Blue,
            FileType::Other => termcolor::Color::Yellow,
        }
    }
}

// ─── Search Mode ────────────────────────────────────────────────────────────

/// How to interpret the search pattern string.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SearchMode {
    /// Try regex first; fall back to substring matching.
    Auto,
    /// Force regex interpretation.
    Regex,
    /// Glob-style pattern matching.
    Glob,
    /// Fixed/literal string matching.
    Fixed,
}

// ─── Pattern ───────────────────────────────────────────────────────────────

/// A compiled search pattern.
#[derive(Debug)]
pub enum Pattern {
    /// A compiled regular expression.
    Regex(Regex),
    /// A compiled glob set.
    Glob(GlobSet),
    /// A fixed/literal substring with case-sensitivity flag.
    Fixed(String, bool),
    /// A plain substring with case-sensitivity flag (fallback).
    Substring(String, bool),
}

impl Pattern {
    /// Create a new [`Pattern`] from a string given a mode and case sensitivity.
    ///
    /// - `Auto`: tries regex first, falls back to substring
    /// - `Regex`: forces regex compilation
    /// - `Glob`: compiles as a glob pattern
    /// - `Fixed`: treats as literal substring
    ///
    /// For `Auto` and `Fixed`, if `case_sensitive` is `None` and the pattern
    /// contains uppercase characters, smart-case mode is used (auto-switch to
    /// case-sensitive).
    pub fn new(pattern: &str, mode: SearchMode, case_sensitive: Option<bool>) -> Self {
        // Smart case: if pattern has uppercase and no explicit case flag, be case-sensitive
        let has_upper = pattern.chars().any(|c| c.is_uppercase());
        let case_sensitive = case_sensitive.unwrap_or(has_upper);

        match mode {
            SearchMode::Glob => {
                let mut builder = globset::GlobSetBuilder::new();
                // Use the glob as-is; the user controls case sensitivity
                let glob = GlobBuilder::new(pattern)
                    .case_insensitive(!case_sensitive)
                    .literal_separator(true)
                    .build()
                    .unwrap_or_else(|_| {
                        // Fallback: treat as literal if glob is invalid
                        GlobBuilder::new(pattern)
                            .case_insensitive(!case_sensitive)
                            .build()
                            .expect("fallback glob should work")
                    });
                builder.add(glob);
                Pattern::Glob(builder.build().unwrap_or_else(|_| GlobSet::empty()))
            }
            SearchMode::Regex => {
                let regex_pattern = if case_sensitive {
                    pattern.to_string()
                } else {
                    format!("(?i){}", pattern)
                };
                Pattern::Regex(
                    Regex::new(&regex_pattern).expect("Regex::new should succeed for Regex mode"),
                )
            }
            SearchMode::Fixed => Pattern::Fixed(pattern.to_string(), case_sensitive),
            SearchMode::Auto => {
                let regex_pattern = if case_sensitive {
                    pattern.to_string()
                } else {
                    format!("(?i){}", pattern)
                };
                if let Ok(re) = Regex::new(&regex_pattern) {
                    return Pattern::Regex(re);
                }
                Pattern::Substring(pattern.to_string(), case_sensitive)
            }
        }
    }

    /// Search for the pattern in `text`, returning the byte range of the match.
    pub fn find(&self, text: &str) -> Option<(usize, usize)> {
        match self {
            Pattern::Regex(re) => re.find(text).map(|m| (m.start(), m.end())),
            Pattern::Glob(gs) => {
                if gs.is_match(text) {
                    Some((0, text.len()))
                } else {
                    None
                }
            }
            Pattern::Fixed(s, case_sensitive) => search_substring(text, s, *case_sensitive),
            Pattern::Substring(s, case_sensitive) => search_substring(text, s, *case_sensitive),
        }
    }
}

fn search_substring(text: &str, pattern: &str, case_sensitive: bool) -> Option<(usize, usize)> {
    if case_sensitive {
        text.find(pattern).map(|pos| (pos, pos + pattern.len()))
    } else {
        let lower_text = text.to_lowercase();
        let lower_pattern = pattern.to_lowercase();
        lower_text
            .find(&lower_pattern)
            .map(|pos| (pos, pos + pattern.len()))
    }
}

// ─── Size Filter ────────────────────────────────────────────────────────────

/// A file size constraint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SizeFilter {
    /// File must be larger than this many bytes.
    Min(u64),
    /// File must be smaller than this many bytes.
    Max(u64),
    /// File must be exactly this many bytes.
    Exactly(u64),
}

impl SizeFilter {
    /// Parse a size string like `+1M`, `-500k`, `100b`.
    ///
    /// Supported units: `b` (bytes), `k`/`kb` (1000), `ki`/`kib` (1024),
    /// `m`/`mb` (1000^2), `mi`/`mib` (1024^2),
    /// `g`/`gb` (1000^3), `gi`/`gib` (1024^3),
    /// `t`/`tb` (1000^4), `ti`/`tib` (1024^4).
    pub fn parse(input: &str) -> Option<Self> {
        let input = input.trim();
        if input.is_empty() {
            return None;
        }

        let (prefix, rest) = if let Some(rest) = input.strip_prefix('+') {
            ("+", rest)
        } else if let Some(rest) = input.strip_prefix('-') {
            ("-", rest)
        } else {
            ("", input)
        };

        let (num_str, unit) = parse_number_with_unit(rest);
        let num: f64 = num_str.parse().ok()?;
        let bytes = unit_to_bytes(num, unit)?;

        match prefix {
            "+" => Some(SizeFilter::Min(bytes as u64)),
            "-" => Some(SizeFilter::Max(bytes as u64)),
            "" => Some(SizeFilter::Exactly(bytes as u64)),
            _ => None,
        }
    }

    /// Check whether the given byte count satisfies this filter.
    pub fn matches(&self, size: u64) -> bool {
        match self {
            SizeFilter::Min(min) => size > *min,
            SizeFilter::Max(max) => size < *max,
            SizeFilter::Exactly(exact) => size == *exact,
        }
    }
}

fn parse_number_with_unit(s: &str) -> (&str, &str) {
    let unit_start = s.len() - s.chars().rev().take_while(|c| !c.is_ascii_digit()).count();
    let (num, unit) = s.split_at(unit_start);
    let unit = unit.trim();
    (num, unit)
}

fn unit_to_bytes(num: f64, unit: &str) -> Option<f64> {
    match unit.to_lowercase().as_str() {
        "" | "b" => Some(num),
        "k" | "kb" => Some(num * 1_000.0),
        "ki" | "kib" => Some(num * 1_024.0),
        "m" | "mb" => Some(num * 1_000_000.0),
        "mi" | "mib" => Some(num * 1_048_576.0),
        "g" | "gb" => Some(num * 1_000_000_000.0),
        "gi" | "gib" => Some(num * 1_073_741_824.0),
        "t" | "tb" => Some(num * 1_000_000_000_000.0),
        "ti" | "tib" => Some(num * 1_099_511_627_776.0),
        _ => None,
    }
}

// ─── Time Filter ────────────────────────────────────────────────────────────

/// A time-based file filter (modified within or before a given duration).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimeFilter {
    /// File modified within this many seconds (newer than).
    Within(u64),
    /// File modified before this many seconds (older than).
    Before(u64),
}

impl TimeFilter {
    /// Parse a time string like `1h`, `30min`, `2d`, `1w`, `2024-01-01`.
    /// Returns the filter and the current reference time.
    pub fn parse(input: &str) -> Option<(Self, std::time::SystemTime)> {
        let input = input.trim().to_lowercase();
        let now = std::time::SystemTime::now();
        let now_secs = now.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();

        // Try to parse as a duration
        if let Some(seconds) = parse_duration(&input) {
            return Some((TimeFilter::Within(seconds), now));
        }

        // Try to parse as a date (YYYY-MM-DD)
        if let Some(timestamp) = parse_date(&input) {
            if timestamp < now_secs {
                let age = now_secs - timestamp;
                return Some((TimeFilter::Before(age), now));
            }
        }

        None
    }

    /// Check whether the given SystemTime satisfies this filter.
    pub fn matches(&self, modified: std::time::SystemTime, now: std::time::SystemTime) -> bool {
        let age = now.duration_since(modified).unwrap_or_default().as_secs();

        match self {
            TimeFilter::Within(seconds) => age <= *seconds,
            TimeFilter::Before(seconds) => age >= *seconds,
        }
    }
}

fn parse_duration(s: &str) -> Option<u64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }

    // Find where the unit starts
    let digit_end = s
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(s.len());
    let (num_str, unit) = s.split_at(digit_end);
    let num: f64 = num_str.parse().ok()?;
    let unit = unit.trim();

    match unit {
        "s" | "sec" | "secs" | "second" | "seconds" => Some(num as u64),
        "m" | "min" | "mins" | "minute" | "minutes" => Some((num * 60.0) as u64),
        "h" | "hr" | "hrs" | "hour" | "hours" => Some((num * 3600.0) as u64),
        "d" | "day" | "days" => Some((num * 86400.0) as u64),
        "w" | "week" | "weeks" => Some((num * 604800.0) as u64),
        "mon" | "month" | "months" => Some((num * 2592000.0) as u64),
        "y" | "yr" | "yrs" | "year" | "years" => Some((num * 31536000.0) as u64),
        "" => Some(num as u64), // bare number = seconds
        _ => None,
    }
}

fn parse_date(s: &str) -> Option<u64> {
    // Format: YYYY-MM-DD or YYYY-MM-DDTHH:MM:SS or YYYY/mm/dd
    let s = s.replace('/', "-");
    let datetime = if s.len() <= 10 {
        chrono::NaiveDate::parse_from_str(&s, "%Y-%m-%d")
            .ok()?
            .and_hms_opt(0, 0, 0)?
    } else {
        chrono::NaiveDateTime::parse_from_str(&s, "%Y-%m-%dT%H:%M:%S").ok()?
    };
    Some(datetime.and_utc().timestamp() as u64)
}

// ─── List Style ─────────────────────────────────────────────────────────────

/// How to format search results in the terminal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ListStyle {
    /// Colorful with icons, truncated paths (default).
    Default,
    /// One result per line, no icons.
    Simple,
    /// Detailed output with size, date, permissions.
    Long,
}

// ─── Matched File ──────────────────────────────────────────────────────────

/// A file found during a search, with metadata for display.
#[derive(Debug, Clone)]
pub struct MatchedFile {
    /// Absolute path to the file.
    pub path: std::path::PathBuf,
    /// Detected file type.
    pub file_type: FileType,
    /// File size in bytes.
    pub size: u64,
    /// Last modification time.
    pub modified: std::time::SystemTime,
    /// Start byte offset of the match within the file's basename.
    pub match_start: Option<usize>,
    /// End byte offset of the match within the file's basename.
    pub match_end: Option<usize>,
    /// Whether this file is empty (0 bytes for files, no children for dirs).
    pub is_empty: bool,
}

// ─── Placeholder expansion for exec mode ────────────────────────────────────

/// Expand placeholders in a command template using file path info.
///
/// Supported placeholders:
/// - `{}` — full path
/// - `{/}` — basename
/// - `{//}` — parent directory
/// - `{.}` — path without extension
/// - `{/.}` — basename without extension
pub fn expand_placeholders(template: &str, path: &Path) -> String {
    let path_str = path.to_string_lossy();
    let basename = path
        .file_name()
        .map(|s| s.to_string_lossy())
        .unwrap_or_default();
    let parent = path
        .parent()
        .map(|p| p.to_string_lossy())
        .unwrap_or_default();
    let without_ext = path.with_extension("").to_string_lossy().to_string();
    let basename_without_ext = path
        .file_stem()
        .map(|s| s.to_string_lossy())
        .unwrap_or_default();

    template
        .replace("{}", &path_str)
        .replace("{/}", &basename)
        .replace("{//}", &parent)
        .replace("{.}", &without_ext)
        .replace("{/.}", &basename_without_ext)
}
