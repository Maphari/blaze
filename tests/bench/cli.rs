use blazetools::bench::cli::BenchArgs;
use clap::Parser;

#[test]
fn test_bench_defaults() {
    let args = BenchArgs::try_parse_from(["bench", "echo", "hello"]).expect("should parse");
    assert_eq!(args.command, vec!["echo", "hello"]);
    assert_eq!(args.count, 10);
    assert_eq!(args.warmup, 2);
}

#[test]
fn test_bench_custom_count() {
    let args = BenchArgs::try_parse_from(["bench", "-c", "50", "ls"]).expect("should parse");
    assert_eq!(args.count, 50);
}

#[test]
fn test_bench_json() {
    let args = BenchArgs::try_parse_from(["bench", "--json", "ls"]).expect("should parse");
    assert!(args.json);
}

#[test]
fn test_bench_csv() {
    let args = BenchArgs::try_parse_from(["bench", "--csv", "ls"]).expect("should parse");
    assert!(args.csv);
}
