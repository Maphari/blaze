//! Tests for `blaze ps` configuration merging and column resolution.
//!
//! Tests the `resolve_columns`, `merge_config` functions and `PsConfigFile`
//! deserialization using public API from `blazetools::ps::config`.

use blazetools::ps::config::{merge_config, resolve_columns, PsConfigFile};
use blazetools::ps::{ColumnSelection, PsArgs};

/// Helper to construct a minimal PsArgs for testing.
fn make_args(columns: Vec<&str>, no_header: bool, limit: Option<usize>) -> PsArgs {
    PsArgs {
        keywords: vec![],
        sort: "cpu".into(),
        tree: false,
        watch: None,
        long: false,
        pids: None,
        user: None,
        summary: false,
        columns: columns.iter().map(|s| s.to_string()).collect(),
        no_header,
        limit,
        list_columns: false,
        config_file: false,
        config_dir: false,
        and_mode: false,
        reverse_sort: false,
    }
}

// ─── resolve_columns ────────────────────────────────────────────────────

#[test]
fn test_resolve_columns_cli_overrides() {
    let args = make_args(vec!["pid", "cpu", "mem"], false, None);
    let config = PsConfigFile::default();
    let cols = resolve_columns(&args, &config);
    assert!(cols.is_some());
    let cols = cols.unwrap();
    assert_eq!(cols.len(), 3);
    assert_eq!(cols[0], ColumnSelection::Pid);
    assert_eq!(cols[1], ColumnSelection::Cpu);
    assert_eq!(cols[2], ColumnSelection::Mem);
}

#[test]
fn test_resolve_columns_no_cli_no_config() {
    let args = make_args(vec![], false, None);
    let config = PsConfigFile::default();
    assert!(resolve_columns(&args, &config).is_none());
}

#[test]
fn test_resolve_columns_cli_partial_invalid() {
    // Invalid names are silently filtered out
    let args = make_args(vec!["pid", "bogus", "mem"], false, None);
    let config = PsConfigFile::default();
    let cols = resolve_columns(&args, &config).unwrap();
    assert_eq!(cols.len(), 2);
    assert_eq!(cols[0], ColumnSelection::Pid);
    assert_eq!(cols[1], ColumnSelection::Mem);
}

#[test]
fn test_resolve_columns_all_invalid_falls_back() {
    let args = make_args(vec!["bogus1", "bogus2"], false, None);
    let config = PsConfigFile::default();
    // If all column names are invalid, resolve_columns returns None (use defaults)
    let cols = resolve_columns(&args, &config).unwrap();
    assert_eq!(cols.len(), 0);
}

// ─── merge_config ────────────────────────────────────────────────────────

#[test]
fn test_merge_config_defaults() {
    let args = make_args(vec![], false, None);
    let config = PsConfigFile::default();
    let m = merge_config(&args, &config);
    assert!(!m.no_header);
    assert!(m.limit.is_none());
}

#[test]
fn test_merge_config_cli_no_header() {
    let args = make_args(vec![], true, None);
    let config = PsConfigFile::default();
    let m = merge_config(&args, &config);
    assert!(m.no_header);
}

#[test]
fn test_merge_config_cli_limit() {
    let args = make_args(vec![], false, Some(50));
    let config = PsConfigFile::default();
    let m = merge_config(&args, &config);
    assert_eq!(m.limit, Some(50));
}

#[test]
fn test_merge_config_config_limit() {
    let args = make_args(vec![], false, None);
    let config = PsConfigFile {
        columns: None,
        sort: None,
        tree: None,
        long: None,
        no_header: None,
        limit: Some(25),
        watch_interval: None,
    };
    let m = merge_config(&args, &config);
    assert_eq!(m.limit, Some(25));
}

#[test]
fn test_merge_config_cli_overrides_config() {
    let args = make_args(vec![], false, Some(10));
    let config = PsConfigFile {
        columns: None,
        sort: None,
        tree: None,
        long: None,
        no_header: None,
        limit: Some(25),
        watch_interval: None,
    };
    let m = merge_config(&args, &config);
    // CLI should override config file
    assert_eq!(m.limit, Some(10));
}

// ─── PsConfigFile deserialization ────────────────────────────────────────

#[test]
fn test_ps_config_file_default() {
    let config = PsConfigFile::default();
    assert!(config.columns.is_none());
    assert!(config.sort.is_none());
    assert!(config.tree.is_none());
    assert!(config.long.is_none());
    assert!(config.no_header.is_none());
    assert!(config.limit.is_none());
    assert!(config.watch_interval.is_none());
}

#[test]
fn test_ps_config_file_deserialize() {
    let toml_str = r#"
columns = ["pid", "cpu", "mem"]
sort = "mem"
tree = true
no_header = true
limit = 50
watch_interval = 3.0
"#;
    let config: PsConfigFile = toml::from_str(toml_str).expect("should deserialize");
    assert_eq!(
        config.columns,
        Some(vec!["pid".into(), "cpu".into(), "mem".into()])
    );
    assert_eq!(config.sort, Some("mem".into()));
    assert_eq!(config.tree, Some(true));
    assert_eq!(config.no_header, Some(true));
    assert_eq!(config.limit, Some(50));
    assert_eq!(config.watch_interval, Some(3.0));
}
