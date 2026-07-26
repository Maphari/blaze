use blazetools::cli::Args;
use clap::Parser;

#[test]
fn test_args_default_values() {
    let args = Args::try_parse_from(["blaze"]).expect("should parse with no args");
    assert!(args.pattern.is_none());
    assert!(args.path.is_none());
    assert!(!args.glob);
    assert!(!args.fixed_strings);
    assert!(!args.regex);
    assert!(!args.full_path);
    assert!(args.file_type.is_none());
    assert!(args.extension.is_none());
    assert!(args.size.is_none());
    assert!(args.exclude.is_empty());
    assert!(!args.case_sensitive);
    assert!(!args.ignore_case);
    assert!(!args.hidden);
    assert!(!args.no_ignore);
    assert!(!args.no_ignore_vcs);
    assert!(!args.unrestricted);
    assert!(!args.follow);
    assert!(!args.absolute_path);
    assert!(!args.list);
    assert!(!args.long);
    assert!(!args.print0);
    assert_eq!(args.color, "auto");
    assert!(!args.sort_by_modified);
    assert!(args.max_depth.is_none());
    assert!(args.max_results.is_none());
    assert!(!args.quiet);
    assert!(args.exec.is_empty());
    assert!(args.exec_batch.is_empty());
}

#[test]
fn test_args_glob_mode() {
    let args = Args::try_parse_from(["blaze", "-g", "*.rs"]).expect("should parse");
    assert!(args.glob);
    assert_eq!(args.pattern.as_deref(), Some("*.rs"));
}

#[test]
fn test_args_fixed_strings() {
    let args = Args::try_parse_from(["blaze", "-F", "exact"]).expect("should parse");
    assert!(args.fixed_strings);
}

#[test]
fn test_args_full_path() {
    let args = Args::try_parse_from(["blaze", "-p", "pattern"]).expect("should parse");
    assert!(args.full_path);
}

#[test]
fn test_args_exclude() {
    let args = Args::try_parse_from(["blaze", "-E", "*.log", "-E", "*.tmp"]).expect("should parse");
    assert_eq!(args.exclude, vec!["*.log", "*.tmp"]);
}

#[test]
fn test_args_size_filter() {
    let args = Args::try_parse_from(["blaze", "-S", "+1M"]).expect("should parse");
    assert_eq!(args.size.as_deref(), Some("+1M"));
}

#[test]
fn test_args_quiet() {
    let args = Args::try_parse_from(["blaze", "-q", "pattern"]).expect("should parse");
    assert!(args.quiet);
}

#[test]
fn test_args_unrestricted() {
    let args = Args::try_parse_from(["blaze", "-u"]).expect("should parse");
    assert!(args.unrestricted);
}

#[test]
fn test_args_follow() {
    let args = Args::try_parse_from(["blaze", "--follow"]).expect("should parse");
    assert!(args.follow);
}

#[test]
fn test_args_absolute_path() {
    let args = Args::try_parse_from(["blaze", "-a"]).expect("should parse");
    assert!(args.absolute_path);
}

#[test]
fn test_args_max_results() {
    let args = Args::try_parse_from(["blaze", "--max-results", "50"]).expect("should parse");
    assert_eq!(args.max_results, Some(50));
}

#[test]
fn test_args_exec() {
    let args = Args::try_parse_from(["blaze", "-x", "vim", "{}"]).expect("should parse");
    assert_eq!(args.exec, vec!["vim", "{}"]);
}

#[test]
fn test_args_exec_batch() {
    let args = Args::try_parse_from(["blaze", "-X", "rm"]).expect("should parse");
    assert_eq!(args.exec_batch, vec!["rm"]);
}

#[test]
fn test_args_ignore_case() {
    let args = Args::try_parse_from(["blaze", "-i"]).expect("should parse");
    assert!(args.ignore_case);
}

#[test]
fn test_args_no_ignore_vcs() {
    let args = Args::try_parse_from(["blaze", "--no-ignore-vcs"]).expect("should parse");
    assert!(args.no_ignore_vcs);
}
