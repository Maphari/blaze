use blazetools::rename::cli::RenameArgs;
use clap::Parser;

#[test]
fn test_rename_defaults() {
    let args = RenameArgs::try_parse_from(["rename", "old", "new"]).expect("should parse");
    assert_eq!(args.pattern, "old");
    assert_eq!(args.replacement, "new");
    assert!(!args.dry_run);
    assert!(!args.regex);
    assert!(!args.force);
}

#[test]
fn test_rename_dry_run() {
    let args = RenameArgs::try_parse_from(["rename", "-n", "old", "new"]).expect("should parse");
    assert!(args.dry_run);
}

#[test]
fn test_rename_regex() {
    let args =
        RenameArgs::try_parse_from(["rename", "-r", r"(\d+)", "ID-$1"]).expect("should parse");
    assert!(args.regex);
}

#[test]
fn test_rename_recursive() {
    let args = RenameArgs::try_parse_from(["rename", "-R", "old", "new"]).expect("should parse");
    assert!(args.recursive);
}

#[test]
fn test_rename_force() {
    let args = RenameArgs::try_parse_from(["rename", "-f", "old", "new"]).expect("should parse");
    assert!(args.force);
}

#[test]
fn test_rename_with_files() {
    let args = RenameArgs::try_parse_from(["rename", "old", "new", "a.txt", "b.txt"])
        .expect("should parse");
    assert_eq!(args.files, vec!["a.txt", "b.txt"]);
}
