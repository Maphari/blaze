use anyhow::Result;
use clap::Parser;
use std::fs;
use std::path::Path;

use crate::diff::cli::DiffArgs;

pub fn run() -> Result<()> {
    let args = DiffArgs::parse();
    run_with_args(args)
}

pub fn run_with_args(args: DiffArgs) -> Result<()> {
    if args.git_mode {
        return show_git_diff(&args);
    }

    let file1 = args.file1.as_deref().unwrap_or_default();
    let file2 = args.file2.as_deref().unwrap_or_default();

    if file1.is_empty() || file2.is_empty() {
        anyhow::bail!("Usage: blaze diff <file1> <file2>  or  blaze diff --git");
    }

    let content1 = read_file_or_dir(file1)?;
    let content2 = read_file_or_dir(file2)?;

    let lines1: Vec<&str> = content1.lines().collect();
    let lines2: Vec<&str> = content2.lines().collect();

    if args.side_by_side {
        print_side_by_side(&lines1, &lines2, file1, file2);
    } else {
        print_unified_diff(
            &lines1,
            &lines2,
            file1,
            file2,
            args.context,
            args.ignore_whitespace,
        );
    }

    Ok(())
}

fn read_file_or_dir(path: &str) -> Result<String> {
    let p = Path::new(path);
    if p.is_dir() {
        let mut entries: Vec<_> = fs::read_dir(p)?
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        entries.sort();
        Ok(entries.join("\n"))
    } else {
        Ok(fs::read_to_string(p)?)
    }
}

fn show_git_diff(args: &DiffArgs) -> Result<()> {
    let repo = git2::Repository::open_from_env()?;

    if let Some(file) = &args.file1 {
        let head = repo.head()?.peel_to_tree()?;
        let mut diff_opts = git2::DiffOptions::new();
        diff_opts.pathspec(file);
        let diff = repo.diff_tree_to_workdir(Some(&head), Some(&mut diff_opts))?;
        print_git_diff_stats(&diff);
        print_git_diff_patches(&diff)?;
    } else {
        let diff = repo.diff_index_to_workdir(None, None)?;
        print_git_diff_stats(&diff);
        print_git_diff_patches(&diff)?;
    }
    Ok(())
}

fn print_git_diff_stats(diff: &git2::Diff) {
    if let Ok(stats) = diff.stats() {
        eprintln!(
            "{} file{} changed, {} insertions(+), {} deletions(-)",
            stats.files_changed(),
            if stats.files_changed() == 1 { "" } else { "s" },
            stats.insertions(),
            stats.deletions()
        );
    }
}

fn print_git_diff_patches(diff: &git2::Diff) -> Result<()> {
    diff.print(git2::DiffFormat::Patch, |_delta, _hunk, line| {
        let sign = match line.origin() {
            '+' => "+",
            '-' => "-",
            _ => " ",
        };
        let content = std::str::from_utf8(line.content()).unwrap_or("");
        print!("{}{}", sign, content);
        true
    })?;
    Ok(())
}

fn print_unified_diff(
    lines1: &[&str],
    lines2: &[&str],
    name1: &str,
    name2: &str,
    _context: usize,
    _ignore_ws: bool,
) {
    println!("--- {}", name1);
    println!("+++ {}", name2);

    // Simple LCS-based diff
    let changes = compute_diff(lines1, lines2);

    for (tag, line) in &changes {
        let prefix = match tag {
            ChangeTag::Equal => " ",
            ChangeTag::Delete => "-",
            ChangeTag::Insert => "+",
        };
        println!("{}{}", prefix, line);
    }
}

fn print_side_by_side(lines1: &[&str], lines2: &[&str], name1: &str, name2: &str) {
    let width = terminal_size::terminal_size()
        .map(|(w, _)| w.0 as usize)
        .unwrap_or(160);
    let half = width / 2 - 2;

    println!("{:<width$} │ {:<width$}", name1, name2, width = half);

    let max_lines = lines1.len().max(lines2.len());
    for i in 0..max_lines {
        let left = lines1.get(i).unwrap_or(&"");
        let right = lines2.get(i).unwrap_or(&"");
        let left_s = truncate(left, half);
        let right_s = truncate(right, half);
        let sep = if left_s != right_s { "│" } else { " " };
        println!(
            "{:<width$} {} {:<width$}",
            left_s,
            sep,
            right_s,
            width = half
        );
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() > max {
        format!("{}…", &s[..max.saturating_sub(1)])
    } else {
        s.to_string()
    }
}

// Simple line-by-line diff using LCS
#[derive(Debug)]
enum ChangeTag {
    Equal,
    Delete,
    Insert,
}

fn compute_diff<'a>(lines1: &[&'a str], lines2: &[&'a str]) -> Vec<(ChangeTag, &'a str)> {
    let m = lines1.len();
    let n = lines2.len();
    let mut dp = vec![vec![0usize; n + 1]; m + 1];

    for i in 1..=m {
        for j in 1..=n {
            if lines1[i - 1] == lines2[j - 1] {
                dp[i][j] = dp[i - 1][j - 1] + 1;
            } else {
                dp[i][j] = dp[i - 1][j].max(dp[i][j - 1]);
            }
        }
    }

    let mut result = Vec::new();
    let mut i = m;
    let mut j = n;

    while i > 0 || j > 0 {
        if i > 0 && j > 0 && lines1[i - 1] == lines2[j - 1] {
            result.push((ChangeTag::Equal, lines1[i - 1]));
            i -= 1;
            j -= 1;
        } else if j > 0 && (i == 0 || dp[i][j - 1] >= dp[i - 1][j]) {
            result.push((ChangeTag::Insert, lines2[j - 1]));
            j -= 1;
        } else {
            result.push((ChangeTag::Delete, lines1[i - 1]));
            i -= 1;
        }
    }

    result.reverse();
    result
}
