use blazetools::log::cli::LogArgs;
use clap::Parser;

#[test]
fn test_log_defaults() {
    let args = LogArgs::try_parse_from(["log", "app.log"]).expect("should parse");
    assert_eq!(args.files, vec!["app.log"]);
    assert!(!args.follow);
    assert_eq!(args.tail, 20);
    assert!(args.filter.is_none());
}

#[test]
fn test_log_follow() {
    let args = LogArgs::try_parse_from(["log", "-f", "app.log"]).expect("should parse");
    assert!(args.follow);
}

#[test]
fn test_log_filter() {
    let args = LogArgs::try_parse_from(["log", "-F", "ERROR", "app.log"]).expect("should parse");
    assert_eq!(args.filter, Some("ERROR".into()));
}

#[test]
fn test_log_highlight() {
    let args =
        LogArgs::try_parse_from(["log", "-H", "-F", "WARN", "app.log"]).expect("should parse");
    assert!(args.highlight);
}

#[test]
fn test_log_invert() {
    let args =
        LogArgs::try_parse_from(["log", "-v", "-F", "DEBUG", "app.log"]).expect("should parse");
    assert!(args.invert_match);
}

#[test]
fn test_log_json_output() {
    let args =
        LogArgs::try_parse_from(["log", "--output", "json", "app.log"]).expect("should parse");
    assert_eq!(args.output, "json");
}

#[test]
fn test_log_custom_tail() {
    let args = LogArgs::try_parse_from(["log", "-n", "100", "app.log"]).expect("should parse");
    assert_eq!(args.tail, 100);
}
