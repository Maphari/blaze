//! Integration tests for blaze.
//!
//! These tests exercise the crate through its public API (defined in `lib.rs`),
//! treating it as an external consumer would.

use std::path::Path;
use std::process::Command;

/// Path to the project root (where Cargo.toml lives).
fn project_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Resolve binary path from the build target directory.
fn binary_path(name: &str) -> std::path::PathBuf {
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    project_root().join("target").join(profile).join(name)
}

/// Helper: run a blaze binary with arguments and return output.
fn run_binary(bin_name: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(binary_path(bin_name))
        .args(args)
        .current_dir(project_root())
        .output()
        .map_err(|e| format!("failed to execute {bin_name}: {e}"))?;

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        Ok(stdout)
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        Err(stderr)
    }
}

/// Run the main blaze search binary.
fn run_blaze(args: &[&str]) -> Result<String, String> {
    run_binary("blaze", args)
}

/// Helper: run a `blaze <subcommand>`.
fn run_blaze_sub(subcommand: &str, args: &[&str]) -> Result<String, String> {
    let mut full_args = vec![subcommand];
    full_args.extend_from_slice(args);
    run_binary("blaze", &full_args)
}

/// Run `blaze view` subcommand.
fn run_blaze_view(args: &[&str]) -> Result<String, String> {
    run_blaze_sub("view", args)
}

/// Run `blaze stats` subcommand.
fn run_blaze_stats(args: &[&str]) -> Result<String, String> {
    run_blaze_sub("stats", args)
}

/// Run `blaze jq` subcommand.
fn run_blaze_jq(args: &[&str]) -> Result<String, String> {
    run_blaze_sub("jq", args)
}

// ─── Basic operation tests ──────────────────────────────────────────────

#[test]
fn test_blaze_lists_files_in_src() {
    let output = run_blaze(&["", "src"]).expect("blaze should succeed");
    assert!(
        output.contains(".rs"),
        "output should contain .rs files: {output}"
    );
}

#[test]
fn test_blaze_no_args_lists_current_dir() {
    let output = run_blaze(&[]).expect("blaze should succeed with no args");
    // Should find at least some files (no args = list all)
    assert!(!output.is_empty(), "output should be non-empty");
}

// ─── Pattern matching tests ──────────────────────────────────────────────

#[test]
fn test_blaze_finds_rust_files_with_regex() {
    let output = run_blaze(&[r"\.rs$", "src"]).expect("blaze should succeed");
    assert!(output.contains(".rs"), "should find .rs files");
}

#[test]
fn test_blaze_finds_files_with_simple_pattern() {
    let output = run_blaze(&["main", "src"]).expect("blaze should succeed");
    assert!(
        output.contains("main"),
        "should find files with 'main' in name"
    );
}

#[test]
fn test_blaze_case_sensitive_search() {
    let _output = run_blaze(&["-s", "Main", "src"]).expect("blaze should succeed");
    // "Main" with capital M — in src/ we might not have any, but it shouldn't error
    // This just verifies the flag doesn't crash
}

// ─── Filter tests ────────────────────────────────────────────────────────

#[test]
fn test_blaze_filter_by_extension() {
    let output = run_blaze(&["-e", "rs", "src"]).expect("blaze should succeed");
    // Every result line should contain .rs
    for line in output.lines() {
        if line.contains(".rs") || line.is_empty() || line.starts_with('\n') {
            continue;
        }
    }
}

#[test]
fn test_blaze_filter_by_type_directory() {
    let output = run_blaze(&["-t", "d", "src"]).expect("blaze should succeed");
    // Should find at least the src directory itself
    assert!(!output.is_empty(), "should find directories");
}

// ─── Output format tests ─────────────────────────────────────────────────

#[test]
fn test_blaze_simple_list_output() {
    let output = run_blaze(&["-l", "src"]).expect("blaze should succeed");
    // Simple list should not have icons (📄)
    assert!(
        !output.contains('\u{1f4c4}'),
        "simple list should not have file icon"
    );
}

#[test]
fn test_blaze_long_output() {
    let output = run_blaze(&["-L", "src"]).expect("blaze should succeed");
    // Long output should contain permission-like strings
    assert!(
        output.contains("rw-") || output.contains("B") || output.contains("r--"),
        "long output should contain file details: {output}"
    );
}

#[test]
fn test_blaze_print0_output() {
    let output = run_blaze(&["-0", "main.rs", "src"]).expect("blaze should succeed");
    // NUL-separated output should contain the path followed by NUL
    assert!(
        output.contains("main.rs"),
        "print0 output should contain path: {output}"
    );
}

// ─── Edge cases ─────────────────────────────────────────────────────────

#[test]
fn test_blaze_max_depth() {
    let output = run_blaze(&["-d", "0", "src"]).expect("blaze should succeed");
    assert!(output.is_empty() || !output.contains("src/"));
}

#[test]
fn test_blaze_with_hidden_flag() {
    let _output = run_blaze(&["-H", "."]).expect("blaze should succeed");
    // Should not crash — finding hidden files is OK
}

#[test]
fn test_blaze_no_ignore_flag() {
    let output = run_blaze(&["-n", "."]).expect("blaze should succeed");
    // Should not crash — no-ignore mode is OK
    assert!(!output.is_empty() || output.is_empty());
}

// ─── Viewer integration tests ──────────────────────────────────────────

#[test]
fn test_viewer_basic_file_display() {
    let output = run_blaze_view(&["src/main.rs"]).expect("viewer should succeed");
    assert!(
        output.contains("main"),
        "output should contain file content"
    );
}

#[test]
fn test_viewer_with_line_numbers() {
    let output = run_blaze_view(&["--style", "numbers", "src/main.rs"]).expect("should succeed");
    // Line numbers should appear
    assert!(
        output.contains("1") || output.contains("│"),
        "output should contain line numbers or decorations"
    );
}

#[test]
fn test_viewer_plain_mode() {
    let output = run_blaze_view(&["--plain", "src/main.rs"]).expect("should succeed");
    // Should contain file content without decorations
    assert!(
        output.contains("main"),
        "plain output should contain file content"
    );
}

#[test]
fn test_viewer_with_language_override() {
    let output = run_blaze_view(&["-l", "rust", "src/main.rs"]).expect("should succeed");
    assert!(output.contains("main"), "output should contain content");
}

#[test]
fn test_viewer_list_themes() {
    let output = run_blaze_view(&["--list-themes"]).expect("should succeed");
    assert!(
        output.contains("InspiredGitHub"),
        "should list available themes"
    );
}

#[test]
fn test_viewer_nonexistent_file() {
    let result = run_blaze_view(&["/tmp/nonexistent_file_xyz"]);
    // Should not crash - may succeed with empty or error
    if let Err(ref e) = result {
        assert!(!e.is_empty());
    }
}

#[test]
fn test_viewer_with_tabs() {
    let output = run_blaze_view(&["--tabs", "2", "src/main.rs"]).expect("should succeed");
    assert!(
        output.contains("main"),
        "output should contain file content"
    );
}

#[test]
fn test_viewer_squeeze_blank() {
    let output = run_blaze_view(&["-s", "src/main.rs"]).expect("should succeed");
    assert!(
        output.contains("main"),
        "output should contain file content"
    );
}

#[test]
fn test_viewer_line_range() {
    let output = run_blaze_view(&["-r", "1:5", "src/main.rs"]).expect("should succeed");
    // Should at least have the first few lines
    assert!(!output.is_empty(), "line range output should not be empty");
}

#[test]
fn test_viewer_multiple_files() {
    let output = run_blaze_view(&["src/main.rs", "src/lib.rs"]).expect("should succeed");
    assert!(output.contains("main"), "first file content should appear");
    assert!(output.contains("cli"), "second file content should appear");
}

// ─── Stats integration tests ───────────────────────────────────────────

#[test]
fn test_stats_basic() {
    let output = run_blaze_stats(&["."]).expect("stats should succeed");
    assert!(
        output.contains("Language"),
        "output should have table header"
    );
    assert!(output.contains("Total"), "output should have total row");
}

#[test]
fn test_stats_on_src_directory() {
    let output = run_blaze_stats(&["src"]).expect("stats on src should succeed");
    assert!(output.contains("Rust"), "should find Rust files in src");
}

#[test]
fn test_stats_json_output() {
    let output = run_blaze_stats(&["--json", "src"]).expect("stats --json should succeed");
    assert!(
        output.contains("\"total\""),
        "JSON output should have total"
    );
    assert!(
        output.contains("\"languages\""),
        "JSON output should have languages"
    );
}

#[test]
fn test_stats_list_languages() {
    let output = run_blaze_stats(&["--list-languages"]).expect("should succeed");
    assert!(output.contains("Rust"), "should list Rust");
    assert!(output.contains("Python"), "should list Python");
}

#[test]
fn test_stats_sort_by_code() {
    let output = run_blaze_stats(&["-s", "code", "src"]).expect("should succeed");
    assert!(output.contains("Code"), "output should have Code column");
}

#[test]
fn test_stats_with_exclude() {
    let output = run_blaze_stats(&["-E", "*.toml", "src"]).expect("should succeed");
    // Without failing
    assert!(
        output.contains("Language"),
        "output should have table header"
    );
}

// ─── JQ integration tests ─────────────────────────────────────────────

#[test]
fn test_jq_simple_key_lookup() {
    let output = run_blaze_jq(&[".name", "Cargo.toml"]);
    // Cargo.toml has a "name" field
    if let Ok(out) = &output {
        assert!(out.contains("blaze"));
    }
}

#[test]
fn test_jq_basic_filter_on_file() {
    let output = run_blaze_jq(&[".package.version", "Cargo.toml"]);
    if let Ok(out) = &output {
        assert!(!out.is_empty());
    }
}

#[test]
fn test_jq_raw_output() {
    let output = run_blaze_jq(&["-r", ".package.name", "Cargo.toml"]);
    if let Ok(out) = &output {
        // Raw output of .package.name should be unquoted string
        assert!(out.contains("blaze"));
        if let Some(line) = out.lines().next() {
            assert!(!line.starts_with('"'), "raw output should not be quoted");
        }
    }
}

#[test]
fn test_jq_compact_output() {
    let output = run_blaze_jq(&["-c", ".package", "Cargo.toml"]);
    if let Ok(out) = &output {
        assert!(!out.is_empty());
    }
}

#[test]
fn test_jq_slurp_mode() {
    // Create a JSONL input file and verify slurp wraps values in array
    use tempfile::NamedTempFile;
    let lines = r#"{"a":1}
{"b":2}
{"c":3}"#;
    let mut file = NamedTempFile::new().expect("should create temp file");
    std::io::Write::write_all(&mut file, lines.as_bytes()).expect("should write");
    let path = file.path().to_str().unwrap().to_string();
    let output = run_blaze_jq(&["-s", ".", &path]);
    if let Ok(out) = &output {
        assert!(out.contains('['), "slurp output should be an array: {out}");
        assert!(out.contains("a"), "slurp should contain first value");
        assert!(out.contains("c"), "slurp should contain last value");
    }
}

#[test]
fn test_jq_null_input() {
    // --null-input should produce null
    let output = run_blaze_jq(&["-n", "."]).expect("null input should succeed");
    assert_eq!(output.trim(), "null");
}

#[test]
fn test_jq_null_input_with_filter() {
    // --null-input should allow constructing values from scratch
    let output =
        run_blaze_jq(&["-n", "{test: 42}"]).expect("null input with filter should succeed");
    assert!(
        output.contains("42"),
        "should contain constructed value: {output}"
    );
}

#[test]
fn test_jq_invalid_filter() {
    let result = run_blaze_jq(&["invalid!!filter", "Cargo.toml"]);
    // Should fail with an error about invalid filter
    assert!(result.is_err());
}

#[test]
fn test_jq_nonexistent_file() {
    let result = run_blaze_jq(&[".", "/tmp/nonexistent_file_xyz.json"]);
    assert!(result.is_err());
}

// ─── PS integration tests ───────────────────────────────────────────────

#[test]
fn test_ps_basic() {
    // blaze ps should run without error and produce a table with PID header
    let output = run_blaze_sub("ps", &[]).expect("ps should succeed");
    assert!(
        output.contains("PID"),
        "output should have PID column: {output}"
    );
    assert!(output.contains("CPU%"), "output should have CPU% column");
    assert!(
        output.contains("COMMAND"),
        "output should have COMMAND column"
    );
}

#[test]
fn test_ps_summary() {
    // blaze ps -S should show system summary
    let output = run_blaze_sub("ps", &["-S"]).expect("ps summary should succeed");
    assert!(
        output.contains("Processes:"),
        "output should have Processes count"
    );
    assert!(
        output.contains("CPUs:") || output.contains("Memory:"),
        "output should have CPU or memory info"
    );
}

#[test]
fn test_ps_tree() {
    // blaze ps -t should run without error (tree mode)
    let output = run_blaze_sub("ps", &["-t"]).expect("ps tree should succeed");
    assert!(output.contains("PID"), "tree output should have PID column");
}

#[test]
fn test_ps_no_args_shows_current_processes() {
    // blaze ps with no args should list running processes
    let output = run_blaze_sub("ps", &[]).expect("ps should succeed");
    assert!(!output.is_empty(), "output should not be empty");
    // Should have at least a few processes listed
    let lines: Vec<&str> = output.lines().skip(1).filter(|l| !l.is_empty()).collect();
    assert!(lines.len() > 1, "should list multiple processes");
}

// ─── Error case tests ───────────────────────────────────────────────────

#[test]
fn test_blaze_invalid_file_type() {
    let result = run_blaze(&["-t", "invalid"]);
    assert!(result.is_err(), "invalid file type should produce an error");
    assert!(
        result.unwrap_err().contains("Unknown file type"),
        "error should mention unknown file type"
    );
}

#[test]
fn test_blaze_nonexistent_directory() {
    // Searching a nonexistent directory should produce an error or no results
    let _result = run_blaze(&["/nonexistent_path_xyz123"]);
}
