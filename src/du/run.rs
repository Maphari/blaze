//! Core logic for `blaze du`.
//!
//! Recursively walks directories, accumulates sizes, and displays
//! results in tree, summary, JSON, or CSV format.

use anyhow::Result;
use clap::Parser;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::du::cli::DuArgs;
use crate::du::config::{load_config_file, merge_config};

// ─── Data structures ─────────────────────────────────────────────────────

/// A single entry in the disk usage tree.
#[derive(Debug, Clone, Serialize)]
pub struct DiskEntry {
    /// Path relative to scan root.
    pub relative: String,
    /// Full path.
    pub path: PathBuf,
    /// Total size in bytes.
    pub size: u64,
    /// Apparent size (sum of file sizes, not disk blocks).
    pub apparent_size: u64,
    /// Whether this entry is a directory.
    pub is_dir: bool,
    /// Child entries (populated for tree view / JSON).
    pub children: Vec<DiskEntry>,
}

// ─── Public API ──────────────────────────────────────────────────────────

/// Run `blaze du` with arguments parsed from the environment.
pub fn run() -> Result<()> {
    let args = DuArgs::parse();
    run_with_args(args)
}

/// Run `blaze du` with already-parsed arguments.
pub fn run_with_args(args: DuArgs) -> Result<()> {
    // Load config file
    let config_file = load_config_file();

    // Handle meta commands
    if args.config_file {
        if let Some(path) = dirs::config_dir().map(|p| p.join("blaze").join("du.toml")) {
            println!("{}", path.display());
        }
        return Ok(());
    }
    if args.config_dir {
        if let Some(path) = dirs::config_dir().map(|p| p.join("blaze")) {
            println!("{}", path.display());
        }
        return Ok(());
    }

    let merged = merge_config(&args, &config_file);

    // Resolve paths to scan
    let scan_paths: Vec<PathBuf> = if args.paths.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        args.paths.iter().map(PathBuf::from).collect()
    };

    // Build exclude patterns
    let exclude_patterns: Vec<globset::Glob> = args
        .exclude
        .iter()
        .filter_map(|p| globset::Glob::new(p).ok())
        .collect();

    // Scan each path
    let mut all_entries: Vec<DiskEntry> = Vec::new();
    for root in &scan_paths {
        let entry = scan_entry(root, &args, &exclude_patterns, 0)?;
        all_entries.push(entry);
    }

    // Sort children of each entry
    for entry in &mut all_entries {
        sort_children(entry, &args.sort, args.reverse);
    }

    // Apply threshold filtering
    for entry in &mut all_entries {
        filter_by_size(entry, &merged);
    }

    // Determine output format
    let show_header = !merged.no_header;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&all_entries)?);
    } else if args.csv {
        if show_header {
            println!("path,size,type");
        }
        print_csv(&all_entries);
    } else if args.summary {
        if show_header {
            println!("{:>12} Path", "Size");
        }
        for entry in &all_entries {
            print_summary_line(entry, &merged);
        }
    } else {
        // Default: tree view
        for entry in &all_entries {
            print_tree_entry(entry, 0, &merged);
        }
    }

    Ok(())
}

// ─── Scanning ────────────────────────────────────────────────────────────

/// Recursively scan a path and compute its total disk usage.
fn scan_entry(
    path: &Path,
    args: &DuArgs,
    exclude_patterns: &[globset::Glob],
    depth: usize,
) -> Result<DiskEntry> {
    let relative = path.to_string_lossy().to_string();

    let metadata = match if args.follow {
        fs::metadata(path)
    } else {
        fs::symlink_metadata(path)
    } {
        Ok(m) => m,
        Err(_) => {
            // Return an empty entry for inaccessible paths
            return Ok(DiskEntry {
                relative: relative.clone(),
                path: path.to_path_buf(),
                size: 0,
                apparent_size: 0,
                is_dir: false,
                children: vec![],
            });
        }
    };

    if !metadata.is_dir() {
        let size = metadata.len();
        return Ok(DiskEntry {
            relative: relative.clone(),
            path: path.to_path_buf(),
            size,
            apparent_size: metadata.len(),
            is_dir: false,
            children: vec![],
        });
    }

    // It's a directory — read its contents
    let mut total_size: u64 = 0;
    let mut total_apparent: u64 = 0;
    let mut children: Vec<DiskEntry> = Vec::new();

    // Check if we should descend deeper
    if args.max_depth.is_none_or(|max| depth < max) {
        let entries = match fs::read_dir(path) {
            Ok(e) => e,
            Err(_) => {
                return Ok(DiskEntry {
                    relative,
                    path: path.to_path_buf(),
                    size: 0,
                    apparent_size: 0,
                    is_dir: true,
                    children: vec![],
                })
            }
        };

        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };

            let child_path = entry.path();

            // Check hidden files
            if !args.all {
                if let Some(name) = child_path.file_name() {
                    if name.to_string_lossy().starts_with('.') {
                        continue;
                    }
                }
            }

            // Check exclude patterns
            let path_str = child_path.to_string_lossy();
            let is_excluded = exclude_patterns
                .iter()
                .any(|g| g.compile_matcher().is_match(path_str.as_ref()));
            if is_excluded {
                continue;
            }

            let child = scan_entry(&child_path, args, exclude_patterns, depth + 1)?;
            total_size += child.size;
            total_apparent += child.apparent_size;
            children.push(child);
        }
    }

    Ok(DiskEntry {
        relative,
        path: path.to_path_buf(),
        size: total_size,
        apparent_size: total_apparent,
        is_dir: true,
        children,
    })
}

// ─── Sorting ─────────────────────────────────────────────────────────────

/// Sort children recursively by the given key.
fn sort_children(entry: &mut DiskEntry, sort_by: &str, reverse: bool) {
    // Sort children first
    for child in &mut entry.children {
        sort_children(child, sort_by, reverse);
    }

    match sort_by.to_lowercase().as_str() {
        "name" => {
            if reverse {
                entry.children.sort_by(|a, b| b.relative.cmp(&a.relative));
            } else {
                entry.children.sort_by_key(|c| c.relative.clone());
            }
        }
        _ => {
            // Default: sort by size (largest first)
            if reverse {
                entry.children.sort_by_key(|c| c.size);
            } else {
                entry.children.sort_by_key(|c| std::cmp::Reverse(c.size));
            }
        }
    }
}

// ─── Filtering ───────────────────────────────────────────────────────────

/// Apply size threshold filters recursively.
fn filter_by_size(entry: &mut DiskEntry, merged: &Merged) {
    // Filter children recursively first
    let mut filtered_children: Vec<DiskEntry> = Vec::new();
    for mut child in entry.children.drain(..) {
        filter_by_size(&mut child, merged);
        // Check if this child should be included
        let size = if merged.apparent_size {
            child.apparent_size
        } else {
            child.size
        };
        if size >= merged.min_size && size <= merged.max_size {
            filtered_children.push(child);
        }
    }
    entry.children = filtered_children;

    // Apply limit
    if let Some(limit) = merged.limit {
        entry.children.truncate(limit);
    }
}

// ─── Merged config ───────────────────────────────────────────────────────

#[derive(Debug)]
pub struct Merged {
    pub no_header: bool,
    pub si: bool,
    pub apparent_size: bool,
    pub min_size: u64,
    pub max_size: u64,
    pub limit: Option<usize>,
}

impl Default for Merged {
    fn default() -> Self {
        Self {
            no_header: false,
            si: false,
            apparent_size: false,
            min_size: 0,
            max_size: u64::MAX,
            limit: None,
        }
    }
}

// ─── Display helpers ─────────────────────────────────────────────────────

/// Format bytes to human-readable string (SI or binary).
fn format_size(bytes: u64, si: bool) -> String {
    const BINARY_UNITS: &[&str] = &["B", "KiB", "MiB", "GiB", "TiB"];
    const SI_UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];

    let units = if si { SI_UNITS } else { BINARY_UNITS };
    let divisor: f64 = if si { 1000.0 } else { 1024.0 };

    let mut size = bytes as f64;
    let mut unit_idx = 0;

    while size >= divisor && unit_idx < units.len() - 1 {
        size /= divisor;
        unit_idx += 1;
    }

    if unit_idx == 0 {
        format!("{:>4} {}", bytes, units[unit_idx])
    } else {
        format!("{:>6.1} {}", size, units[unit_idx])
    }
}

/// Print a tree entry with indentation.
fn print_tree_entry(entry: &DiskEntry, depth: usize, merged: &Merged) {
    let display_size = if merged.apparent_size {
        entry.apparent_size
    } else {
        entry.size
    };
    if depth > 0 && (display_size < merged.min_size || display_size > merged.max_size) {
        return;
    }

    let size_str = format_size(display_size, merged.si);
    let indent = "  ".repeat(depth.saturating_sub(1));
    let prefix = if depth == 0 { "" } else { "├─ " };

    let name = if depth == 0 {
        if entry.relative == "." {
            ".".to_string()
        } else {
            entry.relative.clone()
        }
    } else {
        entry
            .path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| entry.relative.clone())
    };

    let suffix = if entry.is_dir { "/" } else { "" };
    println!("{}{}{} {}{}", indent, prefix, size_str, name, suffix);

    for child in &entry.children {
        print_tree_entry(child, depth + 1, merged);
    }
}

/// Print a summary line for an entry.
fn print_summary_line(entry: &DiskEntry, merged: &Merged) {
    let display_size = if merged.apparent_size {
        entry.apparent_size
    } else {
        entry.size
    };
    let size_str = format_size(display_size, merged.si);
    let name = if entry.relative == "." {
        ".".to_string()
    } else {
        entry.relative.clone()
    };
    let suffix = if entry.is_dir { "/" } else { "" };
    println!("{} {}{}", size_str, name, suffix);
}

/// Print entries as CSV.
fn print_csv(entries: &[DiskEntry]) {
    for entry in entries {
        print_csv_entry(entry, "");
    }
}

fn print_csv_entry(entry: &DiskEntry, prefix: &str) {
    let path_str = if prefix.is_empty() {
        entry.relative.clone()
    } else {
        format!("{}/{}", prefix, entry.relative)
    };
    let type_str = if entry.is_dir { "directory" } else { "file" };
    println!("{},{},{}", path_str, entry.size, type_str);

    for child in &entry.children {
        print_csv_entry(child, &path_str);
    }
}

// ─── Helper to parse size strings ────────────────────────────────────────

/// Parse a size string like "1M", "500k", "2G" into bytes.
pub fn parse_size(input: &str) -> Option<u64> {
    let input = input.trim().to_lowercase();
    if input.is_empty() {
        return None;
    }

    // Find where the unit starts
    let digit_end = input
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(input.len());
    let (num_str, unit) = input.split_at(digit_end);
    let num: f64 = num_str.parse().ok()?;
    let unit = unit.trim();

    match unit {
        "" | "b" => Some(num as u64),
        "k" | "kb" => Some((num * 1_000.0) as u64),
        "ki" | "kib" => Some((num * 1_024.0) as u64),
        "m" | "mb" => Some((num * 1_000_000.0) as u64),
        "mi" | "mib" => Some((num * 1_048_576.0) as u64),
        "g" | "gb" => Some((num * 1_000_000_000.0) as u64),
        "gi" | "gib" => Some((num * 1_073_741_824.0) as u64),
        "t" | "tb" => Some((num * 1_000_000_000_000.0) as u64),
        "ti" | "tib" => Some((num * 1_099_511_627_776.0) as u64),
        _ => None,
    }
}
