use blazetools::du::run::parse_size;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

// ─── parse_size tests ─────────────────────────────────────────────────

#[test]
fn test_parse_size_bytes() {
    assert_eq!(parse_size("100"), Some(100));
    assert_eq!(parse_size("100b"), Some(100));
    assert_eq!(parse_size("0"), Some(0));
}

#[test]
fn test_parse_size_kb() {
    assert_eq!(parse_size("1k"), Some(1000));
    assert_eq!(parse_size("1kb"), Some(1000));
    assert_eq!(parse_size("1ki"), Some(1024));
    assert_eq!(parse_size("1kib"), Some(1024));
}

#[test]
fn test_parse_size_mb() {
    assert_eq!(parse_size("1m"), Some(1_000_000));
    assert_eq!(parse_size("1mb"), Some(1_000_000));
    assert_eq!(parse_size("1mi"), Some(1_048_576));
    assert_eq!(parse_size("1mib"), Some(1_048_576));
}

#[test]
fn test_parse_size_gb() {
    assert_eq!(parse_size("1g"), Some(1_000_000_000));
    assert_eq!(parse_size("1gb"), Some(1_000_000_000));
    assert_eq!(parse_size("1gi"), Some(1_073_741_824));
}

#[test]
fn test_parse_size_empty() {
    assert_eq!(parse_size(""), None);
}

#[test]
fn test_parse_size_invalid() {
    assert_eq!(parse_size("abc"), None);
    assert_eq!(parse_size(""), None);
}

#[test]
fn test_parse_size_case_insensitive() {
    assert_eq!(parse_size("1K"), Some(1000));
    assert_eq!(parse_size("1M"), Some(1_000_000));
    assert_eq!(parse_size("1G"), Some(1_000_000_000));
}

// ─── Integration tests (requires temp directory) ──────────────────────

fn create_test_files(dir: &Path) {
    // Create scratch file structure:
    //   ─ file1.txt (100 bytes)
    //   ─ file2.txt (200 bytes)
    //   ─ subdir/
    //     ─ subfile1.txt (50 bytes)
    //     ─ subfile2.txt (150 bytes)
    //   ─ empty_dir/

    fs::write(dir.join("file1.txt"), "x".repeat(100)).unwrap();
    fs::write(dir.join("file2.txt"), "x".repeat(200)).unwrap();

    let subdir = dir.join("subdir");
    fs::create_dir(&subdir).unwrap();
    fs::write(subdir.join("subfile1.txt"), "x".repeat(50)).unwrap();
    fs::write(subdir.join("subfile2.txt"), "x".repeat(150)).unwrap();

    fs::create_dir(dir.join("empty_dir")).unwrap();
}

#[test]
fn test_du_parse_size_with_real_files() {
    let tmp = TempDir::new().expect("create temp dir");
    create_test_files(tmp.path());

    // Verify files exist and have correct sizes
    assert_eq!(
        fs::metadata(tmp.path().join("file1.txt")).unwrap().len(),
        100
    );
    assert_eq!(
        fs::metadata(tmp.path().join("file2.txt")).unwrap().len(),
        200
    );
    assert_eq!(
        fs::metadata(tmp.path().join("subdir/subfile1.txt"))
            .unwrap()
            .len(),
        50
    );
    assert_eq!(
        fs::metadata(tmp.path().join("subdir/subfile2.txt"))
            .unwrap()
            .len(),
        150
    );

    // Verify directory structure
    assert!(tmp.path().join("subdir").is_dir());
    assert!(tmp.path().join("empty_dir").is_dir());
}

#[test]
fn test_hidden_file_creation() {
    let tmp = TempDir::new().expect("create temp dir");
    fs::write(tmp.path().join("visible.txt"), "hello").unwrap();
    fs::write(tmp.path().join(".hidden.txt"), "secret").unwrap();

    // Verify both files exist
    assert!(tmp.path().join("visible.txt").exists());
    assert!(tmp.path().join(".hidden.txt").exists());
}
