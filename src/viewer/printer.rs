//! Output formatting for the blaze file viewer.
//!
//! Manages decorations (line numbers, grid, git markers) and provides
//! styled terminal output with configurable formatting.

use crate::viewer::ViewerConfig;

/// Manages line-level decorations and output formatting.
pub struct Printer {
    pub show_line_numbers: bool,
    pub show_grid: bool,
    pub show_header: bool,
    pub show_changes: bool,
    pub show_snip: bool,
    pub tab_width: usize,
}

impl Printer {
    /// Create a new printer from viewer configuration.
    pub fn new(config: &ViewerConfig) -> Self {
        Printer {
            show_line_numbers: config.has_style("numbers"),
            show_grid: config.has_style("grid"),
            show_header: config.has_style("header"),
            show_changes: config.has_style("changes"),
            show_snip: config.snip,
            tab_width: config.tab_width,
        }
    }

    /// Format a line with decorations for display.
    pub fn format_line(
        &self,
        line: &str,
        lineno: usize,
        is_continuation: bool,
        max_lineno: usize,
        git_marker: char,
    ) -> String {
        let mut prefix = String::new();

        // Git marker
        if self.show_changes {
            prefix.push(git_marker);
            prefix.push(' ');
        }

        // Grid separator
        if self.show_grid {
            prefix.push_str("│ ");
        }

        // Line number
        if self.show_line_numbers {
            let width = max_lineno.to_string().len().max(4);
            if is_continuation {
                prefix = format!("{:width$} {}", "", prefix, width = width);
            } else {
                prefix = format!("{:width$} {}", lineno, prefix, width = width);
            }
        }

        format!("{}{}", prefix, line)
    }

    /// Expand tabs to spaces.
    pub fn expand_tabs(&self, line: &str) -> String {
        if self.tab_width == 0 || !line.contains('\t') {
            return line.to_string();
        }
        let mut result = String::with_capacity(line.len() * 2);
        for c in line.chars() {
            if c == '\t' {
                let spaces = self.tab_width - (result.len() % self.tab_width);
                for _ in 0..spaces {
                    result.push(' ');
                }
            } else {
                result.push(c);
            }
        }
        result
    }
}
