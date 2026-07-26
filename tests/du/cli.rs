use blazetools::du::cli::DuArgs;
use clap::Parser;

#[test]
fn test_du_defaults() {
    let args = DuArgs::try_parse_from(["du"]).expect("should parse");
    assert!(args.paths.is_empty());
    assert!(!args.all);
    assert!(!args.tree);
    assert!(!args.summary);
    assert!(!args.json);
    assert!(!args.csv);
    assert_eq!(args.sort, "size");
    assert!(!args.reverse);
    assert!(!args.si);
    assert!(!args.apparent_size);
}

#[test]
fn test_du_with_paths() {
    let args = DuArgs::try_parse_from(["du", "src", "tests"]).expect("should parse");
    assert_eq!(args.paths, vec!["src", "tests"]);
}

#[test]
fn test_du_all_flag() {
    let args = DuArgs::try_parse_from(["du", "-a"]).expect("should parse");
    assert!(args.all);
}

#[test]
fn test_du_max_depth() {
    let args = DuArgs::try_parse_from(["du", "-d", "2"]).expect("should parse");
    assert_eq!(args.max_depth, Some(2));
}

#[test]
fn test_du_sort_by_name() {
    let args = DuArgs::try_parse_from(["du", "--sort", "name"]).expect("should parse");
    assert_eq!(args.sort, "name");
}

#[test]
fn test_du_reverse() {
    let args = DuArgs::try_parse_from(["du", "-r"]).expect("should parse");
    assert!(args.reverse);
}

#[test]
fn test_du_summary() {
    let args = DuArgs::try_parse_from(["du", "--summary"]).expect("should parse");
    assert!(args.summary);
}

#[test]
fn test_du_json() {
    let args = DuArgs::try_parse_from(["du", "--json"]).expect("should parse");
    assert!(args.json);
}

#[test]
fn test_du_csv() {
    let args = DuArgs::try_parse_from(["du", "--csv"]).expect("should parse");
    assert!(args.csv);
}

#[test]
fn test_du_si_units() {
    let args = DuArgs::try_parse_from(["du", "--si"]).expect("should parse");
    assert!(args.si);
}

#[test]
fn test_du_apparent_size() {
    let args = DuArgs::try_parse_from(["du", "--apparent-size"]).expect("should parse");
    assert!(args.apparent_size);
}

#[test]
fn test_du_exclude() {
    let args = DuArgs::try_parse_from(["du", "-E", "*.toml", "-E", "*.log"]).expect("should parse");
    assert_eq!(args.exclude, vec!["*.toml", "*.log"]);
}

#[test]
fn test_du_limit() {
    let args = DuArgs::try_parse_from(["du", "-L", "10"]).expect("should parse");
    assert_eq!(args.limit, Some(10));
}

#[test]
fn test_du_min_size() {
    let args = DuArgs::try_parse_from(["du", "-s", "1M"]).expect("should parse");
    assert_eq!(args.min_size, Some("1M".to_string()));
}

#[test]
fn test_du_max_size() {
    let args = DuArgs::try_parse_from(["du", "-S", "500k"]).expect("should parse");
    assert_eq!(args.max_size, Some("500k".to_string()));
}

#[test]
fn test_du_follow() {
    let args = DuArgs::try_parse_from(["du", "--follow"]).expect("should parse");
    assert!(args.follow);
}

#[test]
fn test_du_no_header() {
    let args = DuArgs::try_parse_from(["du", "--no-header"]).expect("should parse");
    assert!(args.no_header);
}

#[test]
fn test_du_config_file() {
    let args = DuArgs::try_parse_from(["du", "--config-file"]).expect("should parse");
    assert!(args.config_file);
}

#[test]
fn test_du_config_dir() {
    let args = DuArgs::try_parse_from(["du", "--config-dir"]).expect("should parse");
    assert!(args.config_dir);
}
