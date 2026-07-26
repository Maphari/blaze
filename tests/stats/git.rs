use blazetools::stats::git::AuthorStats;
use blazetools::stats::git::FileChurn;
use blazetools::stats::git::{collect_git_insights, print_git_insights};
use std::path::PathBuf;

#[test]
fn test_collect_git_insights_empty_outside_repo() {
    let paths = vec![PathBuf::from("/nonexistent")];
    let (authors, churn) = collect_git_insights(&paths);
    assert!(authors.is_empty());
    assert!(churn.is_empty());
}

#[test]
fn test_print_git_insights_no_data() {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = print_git_insights(&[], &[]);
    }));
    assert!(result.is_ok());
}

#[test]
fn test_print_git_insights_with_data() {
    let authors = vec![
        AuthorStats {
            name: "Alice".to_string(),
            commits: 50,
        },
        AuthorStats {
            name: "Bob".to_string(),
            commits: 30,
        },
    ];
    let churn = vec![
        FileChurn {
            path: "src/main.rs".to_string(),
            commits: 10,
        },
        FileChurn {
            path: "src/lib.rs".to_string(),
            commits: 8,
        },
    ];
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = print_git_insights(&authors, &churn);
    }));
    assert!(result.is_ok());
}
