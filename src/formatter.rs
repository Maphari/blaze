//! Terminal output formatting for blaze search results.
//!
//! Supports three display styles:
//! - [`ListStyle::Default`] — colorful with icons and highlighted matches
//! - [`ListStyle::Simple`] — one result per line
//! - [`ListStyle::Long`]     — detailed listing with permissions, size, date
//!
//! Also supports absolute paths and NUL-separated output.

use anyhow::Result;
use chrono::{DateTime, Local};
use std::io::Write;
use std::path::Path;
use termcolor::{Color, ColorChoice, ColorSpec, StandardStream, WriteColor};

use crate::config::Config;
use crate::models::{FileType, ListStyle, MatchedFile};

/// Formats and prints search results to stdout.
pub struct Formatter {
    color_choice: ColorChoice,
    list_style: ListStyle,
    print0: bool,
    root: std::path::PathBuf,
    absolute_path: bool,
}

impl Formatter {
    /// Create a new formatter from the runtime configuration.
    pub fn new(config: &Config) -> Self {
        Formatter {
            color_choice: config.color_choice,
            list_style: config.list_style,
            print0: config.print0,
            root: config.root.clone(),
            absolute_path: config.absolute_path,
        }
    }

    /// Print a single matched file to stdout.
    pub fn print(&self, file: &MatchedFile) -> Result<()> {
        if self.print0 {
            print!("{}\0", file.path.display());
            return Ok(());
        }

        let mut stdout = StandardStream::stdout(self.color_choice);
        let display_path = self.display_path(&file.path);
        let _relative = self.relative_path(&file.path);

        // Adjust match highlight positions from basename to display path
        let (hl_start, hl_end) = file
            .match_start
            .and_then(|start| {
                let end = file.match_end?;
                let base_name = file.path.file_name()?;
                let base_name_str = base_name.to_str()?;
                let display_base_pos = display_path.rfind(base_name_str)?;
                Some((display_base_pos + start, display_base_pos + end))
            })
            .unzip();

        match self.list_style {
            ListStyle::Long => {
                self.format_long(&mut stdout, &display_path, hl_start, hl_end, file)?
            }
            ListStyle::Simple => {
                self.format_simple(&mut stdout, &display_path, hl_start, hl_end)?
            }
            ListStyle::Default => {
                self.format_default(&mut stdout, &display_path, hl_start, hl_end, file)?
            }
        }

        writeln!(&mut stdout)?;
        Ok(())
    }

    /// Print all results, then optionally a summary line to stderr.
    /// Returns the count of results printed.
    pub fn print_all(&self, results: &[MatchedFile]) -> Result<usize> {
        let count = results.len();
        for file in results {
            self.print(file)?;
        }

        // Print summary to stderr (unless simple list, print0, or quiet-like)
        if self.list_style != ListStyle::Simple && !self.print0 && count > 0 {
            eprintln!(
                "\n{} file{} found",
                count,
                if count == 1 { "" } else { "s" }
            );
        }

        Ok(count)
    }

    /// Get the appropriate display path (absolute or relative).
    pub fn display_path(&self, path: &Path) -> String {
        if self.absolute_path {
            path.to_string_lossy().to_string()
        } else {
            self.relative_path(path)
        }
    }

    // ─── Private helpers ─────────────────────────────────────────────────

    /// Compute the path relative to the search root.
    #[allow(dead_code)]
    pub fn relative_path(&self, path: &Path) -> String {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .to_string_lossy()
            .trim_start_matches('/')
            .to_string()
    }

    fn write_highlighted(
        stdout: &mut StandardStream,
        text: &str,
        start: usize,
        end: usize,
        base_color: Color,
    ) -> Result<()> {
        let before = &text[..start];
        let matched = &text[start..end];
        let after = &text[end..];

        if !before.is_empty() {
            stdout.set_color(ColorSpec::new().set_fg(Some(base_color)))?;
            write!(stdout, "{before}")?;
        }

        stdout.set_color(ColorSpec::new().set_fg(Some(Color::Yellow)).set_bold(true))?;
        write!(stdout, "{matched}")?;

        if !after.is_empty() {
            stdout.set_color(ColorSpec::new().set_fg(Some(base_color)))?;
            write!(stdout, "{after}")?;
        }

        stdout.reset()?;
        Ok(())
    }

    fn format_default(
        &self,
        stdout: &mut StandardStream,
        display_path: &str,
        hl_start: Option<usize>,
        hl_end: Option<usize>,
        file: &MatchedFile,
    ) -> Result<()> {
        // Print type-specific icon
        let icon = if file.is_empty {
            FileType::Empty.icon()
        } else {
            file.file_type.icon()
        };
        stdout.set_color(ColorSpec::new().set_fg(Some(file.file_type.color())))?;
        write!(stdout, "{icon} ")?;

        match (hl_start, hl_end) {
            (Some(start), Some(end)) => {
                Self::write_highlighted(stdout, display_path, start, end, file.file_type.color())?;
            }
            _ => {
                stdout.set_color(ColorSpec::new().set_fg(Some(file.file_type.color())))?;
                write!(stdout, "{display_path}")?;
                stdout.reset()?;
            }
        }

        Ok(())
    }

    fn format_simple(
        &self,
        stdout: &mut StandardStream,
        display_path: &str,
        hl_start: Option<usize>,
        hl_end: Option<usize>,
    ) -> Result<()> {
        match (hl_start, hl_end) {
            (Some(start), Some(end)) => {
                Self::write_highlighted(stdout, display_path, start, end, Color::White)?;
            }
            _ => {
                write!(stdout, "{display_path}")?;
            }
        }
        stdout.reset()?;
        Ok(())
    }

    fn format_long(
        &self,
        stdout: &mut StandardStream,
        display_path: &str,
        hl_start: Option<usize>,
        hl_end: Option<usize>,
        file: &MatchedFile,
    ) -> Result<()> {
        // File type indicator
        let type_char = match file.file_type {
            FileType::File => "-",
            FileType::Dir => "d",
            FileType::Symlink => "l",
            FileType::Executable => "-",
            FileType::Empty => "-",
            FileType::Socket => "s",
            FileType::Pipe => "p",
            FileType::CharDevice => "c",
            FileType::BlockDevice => "b",
            FileType::Other => "?",
        };

        // Size (human readable)
        let size = human_size(file.size);

        // Date
        let datetime: DateTime<Local> = file.modified.into();
        let date_str = datetime.format("%b %d %H:%M").to_string();

        // Permissions (simplified)
        let perms = match file.file_type {
            FileType::Dir => "drwxr-xr-x",
            FileType::Symlink => "lrwxr-xr-x",
            FileType::Executable => "-rwxr-xr-x",
            FileType::Socket => "srwxr-xr-x",
            FileType::Pipe => "prw-r--r--",
            FileType::CharDevice => "crw-r--r--",
            FileType::BlockDevice => "brw-r--r--",
            _ => "-rw-r--r--",
        };

        write!(stdout, "{perms} {size} {date_str} {type_char}")?;

        match (hl_start, hl_end) {
            (Some(start), Some(end)) => {
                Self::write_highlighted(stdout, display_path, start, end, Color::White)?;
            }
            _ => {
                write!(stdout, "{display_path}")?;
            }
        }

        stdout.reset()?;
        Ok(())
    }
}

/// Convert a byte count into a human-readable string.
///
/// Supports B, KB, MB, GB, and TB.
///
/// # Examples
///
/// ```
/// use blazetools::formatter::human_size;
/// assert_eq!(human_size(0), "   0 B");
/// assert_eq!(human_size(1024), "  1.0 KB");
/// assert_eq!(human_size(1_048_576), "  1.0 MB");
/// ```
pub fn human_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;

    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }

    if unit_idx == 0 {
        format!("{:>4} B", bytes)
    } else {
        format!("{:>5.1} {}", size, UNITS[unit_idx])
    }
}
