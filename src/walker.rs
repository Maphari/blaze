//! File-system traversal for blaze.

use anyhow::Result;
use ignore::WalkBuilder;
use rayon::prelude::*;
use std::process::{Command, Stdio};

use std::cmp::Reverse;

use crate::config::Config;
use crate::models::{expand_placeholders, FileType, MatchedFile};

/// Walk the filesystem and collect matching files.
pub fn collect_files(config: &Config) -> Result<Vec<MatchedFile>> {
    let mut walk_builder = WalkBuilder::new(&config.root);

    walk_builder
        .hidden(!config.hidden)
        .ignore(!config.no_ignore)
        .git_ignore(!config.no_ignore && !config.no_ignore_vcs)
        .git_global(!config.no_ignore && !config.no_ignore_vcs)
        .git_exclude(!config.no_ignore && !config.no_ignore_vcs)
        .max_depth(config.max_depth)
        .follow_links(config.follow)
        .same_file_system(config.one_file_system);

    // Add exclude patterns
    let exclude_patterns = config.exclude_patterns.clone();
    if !exclude_patterns.is_empty() {
        let root = config.root.clone();
        walk_builder.filter_entry(move |entry| {
            let path = entry.path();
            let relative = path.strip_prefix(&root).unwrap_or(path).to_string_lossy();
            for pattern in &exclude_patterns {
                if let Ok(glob) = globset::GlobBuilder::new(pattern)
                    .literal_separator(true)
                    .build()
                {
                    if glob.compile_matcher().is_match(relative.as_ref()) {
                        return false;
                    }
                }
            }
            true
        });
    }

    let walker = walk_builder.build();

    // Phase 1: collect entries serially
    let mut entries = Vec::new();
    for result in walker {
        let entry = match result {
            Ok(e) => e,
            Err(_) => {
                if config.show_errors {
                    eprintln!("Warning: failed to read entry");
                }
                continue;
            }
        };
        if entry.depth() == 0 {
            continue;
        }
        entries.push(entry);
    }

    let use_full_path = config.full_path;
    let root = &config.root;

    let pattern = &config.pattern;
    let file_type = &config.file_type;
    let extensions = &config.extensions;
    let size_filter = &config.size_filter;
    let time_filter = &config.time_filter;
    let min_depth = config.min_depth;

    // Phase 2: process in parallel
    let results: Vec<MatchedFile> = entries
        .par_iter()
        .filter_map(|entry| {
            let path = entry.path();
            let depth = entry.depth();
            let file_name = path.file_name()?.to_string_lossy();

            // Filter by min depth
            if let Some(min_d) = min_depth {
                if depth < min_d {
                    return None;
                }
            }

            let metadata = entry.metadata().ok()?;
            let size = metadata.len();
            let modified = metadata.modified().unwrap_or(std::time::SystemTime::now());

            // Filter by time
            if let Some((tf, now)) = time_filter {
                if !tf.matches(modified, *now) {
                    return None;
                }
            }

            let search_text = if use_full_path {
                path.strip_prefix(root)
                    .unwrap_or(path)
                    .to_string_lossy()
                    .to_string()
            } else {
                file_name.to_string()
            };

            let ft = FileType::from_dir_entry(entry);
            let is_empty = match ft {
                FileType::File => size == 0,
                FileType::Dir => std::fs::read_dir(path)
                    .map(|mut d| d.next().is_none())
                    .unwrap_or(false),
                _ => false,
            };

            if let Some(expected) = file_type {
                if (*expected == FileType::Empty && !is_empty)
                    || (*expected != FileType::Empty && ft != *expected)
                {
                    return None;
                }
            }

            if let Some(exts) = extensions {
                if !exts.is_empty() {
                    let ext = path
                        .extension()
                        .map(|e| e.to_string_lossy().to_lowercase())
                        .unwrap_or_default();
                    if !exts.contains(&ext) {
                        return None;
                    }
                }
            }

            if let Some(sf) = size_filter {
                if !sf.matches(size) {
                    return None;
                }
            }

            let match_pos = pattern.as_ref().and_then(|p| p.find(&search_text));
            if pattern.is_some() && match_pos.is_none() {
                return None;
            }

            Some(MatchedFile {
                path: path.to_path_buf(),
                file_type: ft,
                size,
                modified,
                match_start: match_pos.map(|(s, _)| s),
                match_end: match_pos.map(|(_, e)| e),
                is_empty,
            })
        })
        .collect();

    Ok(results)
}

/// Sort collected results.
pub fn sort_results(results: &mut [MatchedFile], by_modified: bool) {
    if by_modified {
        results.sort_by_key(|b| Reverse(b.modified));
    } else {
        results.sort_by_key(|a| a.path.clone());
    }
}

/// Truncate results to at most `max` items.
pub fn truncate_results(results: &mut Vec<MatchedFile>, max: usize) {
    if results.len() > max {
        results.truncate(max);
    }
}

/// Execute a command for each search result (parallel).
pub fn exec_per_result(template: &[String], results: &[MatchedFile]) -> Result<()> {
    if template.is_empty() {
        return Ok(());
    }
    let cmd = &template[0];
    let args_template = &template[1..];

    results.par_iter().try_for_each(|file| -> Result<()> {
        let expanded_args: Vec<String> = args_template
            .iter()
            .map(|arg| expand_placeholders(arg, &file.path))
            .collect();

        let status = Command::new(cmd)
            .args(&expanded_args)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .map_err(|e| anyhow::anyhow!("Failed to execute '{}': {e}", cmd))?;

        if !status.success() {
            anyhow::bail!("Command '{}' exited with status: {}", cmd, status);
        }
        Ok(())
    })?;
    Ok(())
}

/// Execute a command once with all search results as arguments.
pub fn exec_batch(template: &[String], results: &[MatchedFile]) -> Result<()> {
    if template.is_empty() || results.is_empty() {
        return Ok(());
    }

    let cmd = &template[0];
    let args_template = &template[1..];

    let mut all_args: Vec<String> = args_template
        .iter()
        .map(|arg| expand_placeholders(arg, &results[0].path))
        .collect();

    for file in results {
        all_args.push(file.path.to_string_lossy().to_string());
    }

    let status = Command::new(cmd)
        .args(&all_args)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| anyhow::anyhow!("Failed to execute '{}': {e}", cmd))?;

    if !status.success() {
        anyhow::bail!("Command '{}' exited with status: {}", cmd, status);
    }
    Ok(())
}
