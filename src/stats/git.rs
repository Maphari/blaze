//! Git insights: author statistics and code churn.
//!
//! Walks git history (up to 1000 commits) to count commits per author
//! and commits per file for churn analysis.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use std::cmp::Reverse;

use anyhow::Result;

/// Per-author commit statistics.
pub struct AuthorStats {
    pub name: String,
    pub commits: usize,
}

/// Per-file change frequency (code churn).
pub struct FileChurn {
    pub path: String,
    pub commits: usize,
}

/// Collect Git insights from the repository at or above the given paths.
pub fn collect_git_insights(paths: &[PathBuf]) -> (Vec<AuthorStats>, Vec<FileChurn>) {
    let repo_path = paths.first().map(|p| p.as_path()).unwrap_or(Path::new("."));
    let repo = match git2::Repository::discover(repo_path) {
        Ok(r) => r,
        Err(_) => return (vec![], vec![]),
    };

    if repo.workdir().is_none() {
        return (vec![], vec![]);
    }

    let mut revwalk = match repo.revwalk() {
        Ok(r) => r,
        Err(_) => return (vec![], vec![]),
    };

    if revwalk.push_head().is_err() {
        return (vec![], vec![]);
    }

    let mut author_map: HashMap<String, usize> = HashMap::new();
    let mut churn_map: HashMap<String, usize> = HashMap::new();
    const MAX_COMMITS: usize = 1000;

    for oid_result in revwalk.take(MAX_COMMITS) {
        let oid = match oid_result {
            Ok(o) => o,
            Err(_) => continue,
        };
        let commit = match repo.find_commit(oid) {
            Ok(c) => c,
            Err(_) => continue,
        };

        let author_name = commit.author().name().unwrap_or("Unknown").to_string();
        *author_map.entry(author_name).or_insert(0) += 1;

        let tree = match commit.tree() {
            Ok(t) => t,
            Err(_) => continue,
        };
        let parent_tree = if commit.parent_count() > 0 {
            commit.parent(0).ok().and_then(|p| p.tree().ok())
        } else {
            None
        };

        let diff = match repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), None) {
            Ok(d) => d,
            Err(_) => continue,
        };

        let mut file_cb = |delta: git2::DiffDelta<'_>, _: f32| -> bool {
            if let Some(file) = delta.new_file().path() {
                let relative = file.to_string_lossy().to_string();
                *churn_map.entry(relative).or_insert(0) += 1;
            }
            true
        };

        let _ = diff.foreach(
            &mut file_cb,
            None::<&mut dyn FnMut(git2::DiffDelta<'_>, git2::DiffBinary<'_>) -> bool>,
            None::<&mut dyn FnMut(git2::DiffDelta<'_>, git2::DiffHunk<'_>) -> bool>,
            None::<
                &mut dyn FnMut(
                    git2::DiffDelta<'_>,
                    Option<git2::DiffHunk<'_>>,
                    git2::DiffLine<'_>,
                ) -> bool,
            >,
        );
    }

    let mut authors: Vec<AuthorStats> = author_map
        .into_iter()
        .map(|(name, commits)| AuthorStats { name, commits })
        .collect();
    authors.sort_by_key(|a| Reverse(a.commits));

    let mut churn: Vec<FileChurn> = churn_map
        .into_iter()
        .map(|(path, commits)| FileChurn { path, commits })
        .collect();
    churn.sort_by_key(|c| Reverse(c.commits));
    churn.truncate(20);

    (authors, churn)
}

/// Print Git insights (author statistics and code churn).
pub fn print_git_insights(authors: &[AuthorStats], top_churn: &[FileChurn]) -> Result<()> {
    let sep = "─".repeat(79);

    if !authors.is_empty() {
        println!();
        println!("{sep}");
        println!("   Git Author Statistics");
        println!("{sep}");
        println!(" {:<20} {:>8}", "Author", "Commits");
        println!("{sep}");

        for author in authors.iter().take(15) {
            println!(" {:<20} {:>8}", author.name, author.commits);
        }
        println!("{sep}");
        let total_commits: usize = authors.iter().map(|a| a.commits).sum();
        println!(" {:<20} {:>8}", "Total", total_commits);
        println!("{sep}");
    }

    if !top_churn.is_empty() {
        println!();
        println!("{sep}");
        println!("   Code Churn — Top Changed Files");
        println!("{sep}");
        println!(" {:>8}  File", "Commits");
        println!("{sep}");

        for file in top_churn {
            println!(" {:>8}  {}", file.commits, file.path);
        }
        println!("{sep}");
    }

    if authors.is_empty() && top_churn.is_empty() {
        println!("No Git repository found or no commits available.");
    }

    Ok(())
}
