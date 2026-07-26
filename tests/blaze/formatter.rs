use blazetools::config::Config;
use blazetools::formatter::{human_size, Formatter};
use blazetools::models::{FileType, ListStyle, MatchedFile};
use std::path::Path;
use std::path::PathBuf;
use std::time::SystemTime;
use termcolor::ColorChoice;

// ─── human_size tests ────────────────────────────────────────────────

#[test]
fn test_human_size_zero() {
    assert_eq!(human_size(0), "   0 B");
}

#[test]
fn test_human_size_bytes() {
    assert_eq!(human_size(1), "   1 B");
    assert_eq!(human_size(500), " 500 B");
    assert_eq!(human_size(1023), "1023 B");
}

#[test]
fn test_human_size_kilobytes() {
    assert_eq!(human_size(1024), "  1.0 KB");
    assert_eq!(human_size(2048), "  2.0 KB");
    assert_eq!(human_size(1536), "  1.5 KB");
    assert_eq!(human_size(1024 * 1024 - 1), "1024.0 KB");
}

#[test]
fn test_human_size_megabytes() {
    let one_mb = 1024 * 1024;
    assert_eq!(human_size(one_mb), "  1.0 MB");
    assert_eq!(human_size(5 * one_mb), "  5.0 MB");
}

#[test]
fn test_human_size_gigabytes() {
    let one_gb = 1024 * 1024 * 1024;
    assert_eq!(human_size(one_gb), "  1.0 GB");
    assert_eq!(human_size(2 * one_gb), "  2.0 GB");
}

// ─── Formatter tests ─────────────────────────────────────────────────

fn test_config(absolute: bool, style: ListStyle) -> Config {
    Config {
        color_choice: ColorChoice::Never,
        list_style: style,
        print0: false,
        root: PathBuf::from("/test/root"),
        pattern: None,
        file_type: None,
        extensions: None,
        size_filter: None,
        time_filter: None,
        exclude_patterns: vec![],
        full_path: false,
        hidden: false,
        no_ignore: false,
        no_ignore_vcs: false,
        max_depth: None,
        min_depth: None,
        one_file_system: false,
        show_errors: false,
        threads: None,
        max_results: None,
        absolute_path: absolute,
        sort_by_modified: false,
        follow: false,
        quiet: false,
        exec_template: None,
        exec_batch_template: None,
    }
}

#[test]
fn test_relative_path_subdirectory() {
    let formatter = Formatter::new(&test_config(false, ListStyle::Simple));
    let rel = formatter.relative_path(&PathBuf::from("/test/root/sub/file.txt"));
    assert_eq!(rel, "sub/file.txt");
}

#[test]
fn test_relative_path_when_path_is_root() {
    let formatter = Formatter::new(&test_config(false, ListStyle::Simple));
    let rel = formatter.relative_path(Path::new("/test/root"));
    assert_eq!(rel, "");
}

#[test]
fn test_absolute_path_output() {
    let formatter = Formatter::new(&test_config(true, ListStyle::Simple));
    let display = formatter.display_path(&PathBuf::from("/test/root/file.txt"));
    assert_eq!(display, "/test/root/file.txt");
}

#[test]
fn test_relative_path_output() {
    let formatter = Formatter::new(&test_config(false, ListStyle::Simple));
    let display = formatter.display_path(&PathBuf::from("/test/root/file.txt"));
    assert_eq!(display, "file.txt");
}

#[test]
fn test_print_all_count() {
    let formatter = Formatter::new(&test_config(false, ListStyle::Simple));
    let files = vec![
        MatchedFile {
            path: PathBuf::from("/tmp/a.txt"),
            file_type: FileType::File,
            size: 10,
            modified: SystemTime::now(),
            match_start: None,
            match_end: None,
            is_empty: false,
        },
        MatchedFile {
            path: PathBuf::from("/tmp/b.txt"),
            file_type: FileType::File,
            size: 20,
            modified: SystemTime::now(),
            match_start: None,
            match_end: None,
            is_empty: false,
        },
    ];
    let count = formatter
        .print_all(&files)
        .expect("print_all should succeed");
    assert_eq!(count, 2);
}

#[test]
fn test_print0_mode_output() {
    let mut config = test_config(false, ListStyle::Default);
    config.print0 = true;
    let formatter = Formatter::new(&config);
    let file = MatchedFile {
        path: PathBuf::from("/tmp/test.txt"),
        file_type: FileType::File,
        size: 100,
        modified: SystemTime::now(),
        match_start: None,
        match_end: None,
        is_empty: false,
    };
    formatter
        .print(&file)
        .expect("print should succeed in print0 mode");
}
