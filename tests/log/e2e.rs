//! End-to-end integration tests for `blaze log`.
//!
//! Creates temporary log files, runs the blaze binary, and verifies output.

use std::io::Write;
use std::path::Path;
use std::process::Command;

/// Path to the project root (where Cargo.toml lives).
fn project_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Run `blaze log` with the given arguments and return stdout.
fn run_blaze_log(args: &[&str]) -> Result<String, String> {
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let binary = project_root().join("target").join(profile).join("blaze");
    let mut full_args = vec!["log"];
    full_args.extend_from_slice(args);

    let output = Command::new(&binary)
        .args(full_args)
        .current_dir(project_root())
        .output()
        .map_err(|e| format!("failed to execute blaze: {e}"))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        Err(stderr)
    }
}

/// Create a temporary log file with sample content.
fn create_temp_log(lines: &[&str]) -> (tempfile::NamedTempFile, String) {
    let mut file = tempfile::NamedTempFile::new().expect("should create temp file");
    for line in lines {
        writeln!(file, "{}", line).expect("should write line");
    }
    let path = file.path().to_str().unwrap().to_string();
    (file, path)
}

#[test]
fn test_log_e2e_basic_view() {
    let (_file, path) = create_temp_log(&[
        "INFO: Server started on port 8080",
        "DEBUG: Loading configuration",
        "ERROR: Connection timeout to database",
        "WARN: Disk space running low (85%)",
        "INFO: Request processed in 42ms",
    ]);

    let output = run_blaze_log(&[&path]).expect("blaze log should succeed");
    assert!(
        output.contains("Server started"),
        "should contain log content"
    );
    assert!(
        output.contains("Connection timeout"),
        "should contain all lines"
    );
    assert!(output.contains("Disk space"), "should contain all lines");
}

#[test]
fn test_log_e2e_filter() {
    let (_file, path) = create_temp_log(&[
        "INFO: Server started",
        "ERROR: Connection failed",
        "WARN: High memory usage",
        "ERROR: Disk full",
        "INFO: Request ok",
    ]);

    let output =
        run_blaze_log(&["-F", "ERROR", &path]).expect("blaze log with filter should succeed");
    assert!(
        output.contains("Connection failed"),
        "should contain ERROR lines"
    );
    assert!(output.contains("Disk full"), "should contain ERROR lines");
    assert!(
        !output.contains("Server started"),
        "should NOT contain INFO lines"
    );
    assert!(
        !output.contains("High memory"),
        "should NOT contain WARN lines"
    );
}

#[test]
fn test_log_e2e_invert_match() {
    let (_file, path) = create_temp_log(&[
        "DEBUG: Verbose output",
        "INFO: Normal operation",
        "DEBUG: Another debug",
        "WARN: Something unusual",
    ]);

    let output =
        run_blaze_log(&["-v", "-F", "DEBUG", &path]).expect("blaze log with invert should succeed");
    assert!(
        !output.contains("Verbose output"),
        "should NOT contain DEBUG lines"
    );
    assert!(
        !output.contains("Another debug"),
        "should NOT contain DEBUG lines"
    );
    assert!(
        output.contains("Normal operation"),
        "should contain non-DEBUG lines"
    );
    assert!(
        output.contains("Something unusual"),
        "should contain non-DEBUG lines"
    );
}

#[test]
fn test_log_e2e_tail() {
    let (_file, path) = create_temp_log(&["Line 1", "Line 2", "Line 3", "Line 4", "Line 5"]);

    let output = run_blaze_log(&["-n", "3", &path]).expect("blaze log with tail should succeed");
    // With tail=3, should only show last 3 lines
    assert!(!output.contains("Line 1"), "tail should skip early lines");
    assert!(!output.contains("Line 2"), "tail should skip early lines");
    assert!(output.contains("Line 3"), "tail should include line 3");
    assert!(output.contains("Line 4"), "tail should include line 4");
    assert!(output.contains("Line 5"), "tail should include line 5");
}

#[test]
fn test_log_e2e_json_output() {
    let (_file, path) = create_temp_log(&["INFO: Test message", "ERROR: Something broke"]);

    let output =
        run_blaze_log(&["--output", "json", &path]).expect("blaze log json should succeed");
    // JSON output should have "line" keys
    assert!(
        output.contains("\"line\""),
        "JSON output should contain 'line' field"
    );
    assert!(
        output.contains("Test message"),
        "JSON output should contain log content"
    );
    assert!(
        output.contains("Something broke"),
        "JSON output should contain error"
    );
}

#[test]
fn test_log_e2e_csv_output() {
    let (_file, path) = create_temp_log(&["timestamp, INFO, startup complete"]);

    let output = run_blaze_log(&["--output", "csv", &path]).expect("blaze log csv should succeed");
    // CSV output should have quoted fields
    assert!(output.contains('"'), "CSV output should be quoted");
    assert!(
        output.contains("startup"),
        "CSV output should contain content"
    );
}

#[test]
fn test_log_e2e_empty_file() {
    let file = tempfile::NamedTempFile::new().expect("should create temp file");
    let path = file.path().to_str().unwrap().to_string();

    let output = run_blaze_log(&[&path]).expect("blaze log on empty file should succeed");
    assert!(output.is_empty(), "empty file should produce no output");
}

#[test]
fn test_log_e2e_nonexistent_file() {
    // blaze log prints errors to stderr and continues (exit code 0)
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let binary = project_root().join("target").join(profile).join("blaze");
    let output = Command::new(&binary)
        .args(["log", "/tmp/nonexistent_log_file_xyz.log"])
        .current_dir(project_root())
        .output()
        .expect("should execute");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("File not found")
            || stderr.contains("No such file")
            || stderr.contains("doesn't exist"),
        "stderr should mention the file doesn't exist, got: {stderr}"
    );
}

#[test]
fn test_log_e2e_highlight() {
    let (_file, path) = create_temp_log(&[
        "INFO: All good",
        "ERROR: Critical failure!",
        "WARN: Something to watch",
    ]);

    let output = run_blaze_log(&["-H", "-F", "ERROR", &path])
        .expect("blaze log with highlight should succeed");
    assert!(output.contains("Critical"), "should contain matched line");
}
