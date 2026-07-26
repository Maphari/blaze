use blazetools::diff::cli::DiffArgs;
use clap::Parser;

#[test]
fn test_diff_defaults() {
    let args = DiffArgs::try_parse_from(["diff", "a.txt", "b.txt"]).expect("should parse");
    assert_eq!(args.file1.unwrap(), "a.txt");
    assert_eq!(args.file2.unwrap(), "b.txt");
    assert!(!args.git_mode);
    assert_eq!(args.context, 3);
}

#[test]
fn test_diff_git_mode() {
    let args = DiffArgs::try_parse_from(["diff", "--git"]).expect("should parse");
    assert!(args.git_mode);
}

#[test]
fn test_diff_side_by_side() {
    let args = DiffArgs::try_parse_from(["diff", "-s", "a", "b"]).expect("should parse");
    assert!(args.side_by_side);
}

#[test]
fn test_diff_custom_context() {
    let args = DiffArgs::try_parse_from(["diff", "-C", "10", "a", "b"]).expect("should parse");
    assert_eq!(args.context, 10);
}

#[test]
fn test_diff_ignore_whitespace() {
    let args = DiffArgs::try_parse_from(["diff", "-w", "a", "b"]).expect("should parse");
    assert!(args.ignore_whitespace);
}
