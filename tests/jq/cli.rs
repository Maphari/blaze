use blazetools::jq::cli::JqArgs;
use clap::Parser;

#[test]
fn test_jq_args_basic() {
    let args = JqArgs::try_parse_from(["blaze", ".foo", "data.json"]).expect("should parse");
    assert_eq!(args.filter, ".foo");
    assert_eq!(args.files, vec!["data.json"]);
}

#[test]
fn test_jq_args_stdin() {
    let args = JqArgs::try_parse_from(["blaze", ".foo"]).expect("should parse");
    assert_eq!(args.filter, ".foo");
    assert!(args.files.is_empty());
}

#[test]
fn test_jq_args_raw_output() {
    let args = JqArgs::try_parse_from(["blaze", "-r", ".name", "in.json"]).expect("should parse");
    assert!(args.raw_output);
}

#[test]
fn test_jq_args_compact() {
    let args =
        JqArgs::try_parse_from(["blaze", "-c", ".items[]", "in.json"]).expect("should parse");
    assert!(args.compact_output);
}

#[test]
fn test_jq_args_monochrome() {
    let args = JqArgs::try_parse_from(["blaze", "--monochrome", ".foo"]).expect("should parse");
    assert!(args.monochrome);
}

#[test]
fn test_jq_args_complex_filter() {
    let args =
        JqArgs::try_parse_from(["blaze", ".items | .[] | {name, value}"]).expect("should parse");
    assert_eq!(args.filter, ".items | .[] | {name, value}");
}
