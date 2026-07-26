//! Git diff helper for `blaze view`.
//!
//! Provides [`get_git_diff_lines`] for collecting modified line numbers
//! from a file's git diff against HEAD.

use std::path::Path;

/// Get modified line numbers for a file by comparing working directory with HEAD.
pub(crate) fn get_git_diff_lines(path: &Path) -> Vec<usize> {
    let repo = match git2::Repository::discover(path) {
        Ok(r) => r,
        Err(_) => return vec![],
    };
    let repo_path = match repo.workdir() {
        Some(p) => p.to_path_buf(),
        None => return vec![],
    };
    let relative = match path.strip_prefix(&repo_path) {
        Ok(p) => p,
        Err(_) => return vec![],
    };

    let head_tree = match repo.head().and_then(|h| h.peel_to_tree()) {
        Ok(t) => t,
        Err(_) => return vec![],
    };

    let diff = match repo.diff_tree_to_workdir(Some(&head_tree), None) {
        Ok(d) => d,
        Err(_) => return vec![],
    };

    let mut changed_lines = Vec::new();

    let mut file_cb = |delta: git2::DiffDelta<'_>, _: f32| -> bool {
        delta.new_file().path().is_some_and(|p| p == relative)
    };
    let mut hunk_cb = |_delta: git2::DiffDelta<'_>, hunk: git2::DiffHunk<'_>| -> bool {
        let start = hunk.new_start() as usize;
        let count = hunk.new_lines() as usize;
        for i in 0..count {
            changed_lines.push(start + i);
        }
        true
    };

    let _ = diff.foreach(
        &mut file_cb,
        None::<&mut dyn FnMut(git2::DiffDelta<'_>, git2::DiffBinary<'_>) -> bool>,
        Some(&mut hunk_cb),
        None::<
            &mut dyn FnMut(
                git2::DiffDelta<'_>,
                Option<git2::DiffHunk<'_>>,
                git2::DiffLine<'_>,
            ) -> bool,
        >,
    );

    changed_lines
}
