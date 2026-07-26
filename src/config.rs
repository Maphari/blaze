//! Runtime configuration for blaze.
//!
//! [`Config`] holds the resolved, validated settings derived from the
//! raw CLI arguments. It owns owned values so it can be passed around
//! without lifetime annotations.

use anyhow::Result;
use termcolor::ColorChoice;

use crate::cli::Args;
use crate::models::{FileType, ListStyle, Pattern, SearchMode, SizeFilter, TimeFilter};

/// Resolved runtime configuration for a blaze search.
pub struct Config {
    /// The search pattern, if any.
    pub pattern: Option<Pattern>,
    /// Absolute root directory for the search.
    pub root: std::path::PathBuf,
    /// Optional file-type filter.
    pub file_type: Option<FileType>,
    /// Optional list of allowed file extensions.
    pub extensions: Option<Vec<String>>,
    /// Optional size filter.
    pub size_filter: Option<SizeFilter>,
    /// Optional time filter.
    pub time_filter: Option<(TimeFilter, std::time::SystemTime)>,
    /// Glob patterns to exclude.
    pub exclude_patterns: Vec<String>,
    /// Whether to match against full path instead of basename.
    pub full_path: bool,
    /// Whether to include hidden files/directories.
    pub hidden: bool,
    /// Whether to ignore .gitignore rules entirely.
    pub no_ignore: bool,
    /// Whether to ignore VCS-only ignore rules.
    pub no_ignore_vcs: bool,
    /// Minimum depth.
    pub min_depth: Option<usize>,
    /// Whether to stay on one file system.
    pub one_file_system: bool,
    /// Number of threads.
    pub threads: Option<usize>,
    /// Whether to display filesystem errors.
    pub show_errors: bool,
    /// When to use ANSI color in output.
    pub color_choice: ColorChoice,
    /// Maximum directory traversal depth.
    pub max_depth: Option<usize>,
    /// Maximum number of results.
    pub max_results: Option<usize>,
    /// How to format results.
    pub list_style: ListStyle,
    /// Whether to separate results by NUL character.
    pub print0: bool,
    /// Whether to show absolute paths in output.
    pub absolute_path: bool,
    /// Whether to sort by modification time (newest first).
    pub sort_by_modified: bool,
    /// Whether to follow symbolic links.
    pub follow: bool,
    /// Quiet mode: suppress output, only return exit code.
    pub quiet: bool,
    /// Command template for per-result execution.
    pub exec_template: Option<Vec<String>>,
    /// Command template for batch execution.
    pub exec_batch_template: Option<Vec<String>>,
}

impl Config {
    /// Build a [`Config`] from parsed CLI arguments.
    pub fn from_args(args: &Args) -> Result<Self> {
        let color_choice = match args.color.as_str() {
            "always" => ColorChoice::Always,
            "never" => ColorChoice::Never,
            _ => ColorChoice::Auto,
        };

        let search_mode = if args.glob {
            SearchMode::Glob
        } else if args.fixed_strings {
            SearchMode::Fixed
        } else if args.regex {
            SearchMode::Regex
        } else {
            SearchMode::Auto
        };

        let case_sensitive = if args.case_sensitive {
            Some(true)
        } else if args.ignore_case {
            Some(false)
        } else {
            None
        };

        let file_type = if let Some(ft) = &args.file_type {
            let chars: Vec<char> = ft.chars().collect();
            if chars.len() == 1 {
                FileType::from_char(chars[0])
                    .ok_or_else(|| anyhow::anyhow!(
                        "Unknown file type '{}'. Use f(ile), d(irectory), l(symlink), x(executable), e(mpty), s(ocket), p(ipe), c(har-device), b(lock-device)",
                        ft
                    ))
                    .map(Some)
            } else {
                Ok(Some(match ft.to_lowercase().as_str() {
                    "f" | "file" => FileType::File,
                    "d" | "dir" | "directory" => FileType::Dir,
                    "l" | "symlink" | "link" => FileType::Symlink,
                    "x" | "executable" => FileType::Executable,
                    "e" | "empty" => FileType::Empty,
                    "s" | "socket" => FileType::Socket,
                    "p" | "pipe" | "fifo" => FileType::Pipe,
                    "c" | "char-device" | "char" => FileType::CharDevice,
                    "b" | "block-device" | "block" => FileType::BlockDevice,
                    _ => anyhow::bail!("Unknown file type '{}'", ft),
                }))
            }?
        } else {
            None
        };

        let extensions = args.extension.as_ref().map(|ext| {
            ext.split(',')
                .map(|s| s.trim().trim_start_matches('.').to_lowercase())
                .collect()
        });

        let size_filter = args.size.as_ref().and_then(|s| SizeFilter::parse(s));

        // Parse time filter - changed-within takes priority over changed-before
        let time_filter = args
            .changed_within
            .as_ref()
            .and_then(|s| TimeFilter::parse(s))
            .or_else(|| {
                args.changed_before
                    .as_ref()
                    .and_then(|s| TimeFilter::parse(s))
            });

        let pattern = args
            .pattern
            .as_ref()
            .map(|p| Pattern::new(p, search_mode, case_sensitive));

        let root_path = args
            .path
            .as_ref()
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().expect("Failed to get current dir"));

        let root = if root_path.is_absolute() {
            root_path
        } else {
            std::env::current_dir()
                .expect("Failed to get current dir")
                .join(root_path)
        };

        let list_style = if args.long {
            ListStyle::Long
        } else if args.list {
            ListStyle::Simple
        } else {
            ListStyle::Default
        };

        let hidden = args.hidden || args.unrestricted;
        let no_ignore = args.no_ignore || args.unrestricted;

        let exec_template = if !args.exec.is_empty() {
            Some(args.exec.clone())
        } else {
            None
        };

        let exec_batch_template = if !args.exec_batch.is_empty() {
            Some(args.exec_batch.clone())
        } else {
            None
        };

        Ok(Config {
            pattern,
            root,
            file_type,
            extensions,
            size_filter,
            time_filter,
            exclude_patterns: args.exclude.clone(),
            full_path: args.full_path,
            hidden,
            no_ignore,
            no_ignore_vcs: args.no_ignore_vcs,
            one_file_system: args.one_file_system,
            show_errors: args.show_errors,
            threads: args.threads,
            min_depth: args.min_depth,
            color_choice,
            max_depth: args.max_depth,
            max_results: args.max_results,
            list_style,
            print0: args.print0,
            absolute_path: args.absolute_path,
            sort_by_modified: args.sort_by_modified,
            follow: args.follow,
            quiet: args.quiet,
            exec_template,
            exec_batch_template,
        })
    }
}
