use blazetools::models::{
    expand_placeholders, FileType, Pattern, SearchMode, SizeFilter, TimeFilter,
};
use std::path::Path;
use std::time::SystemTime;

// ─── FileType tests ───────────────────────────────────────────────────

#[test]
fn test_file_type_icon() {
    assert_eq!(FileType::File.icon(), "\u{1f4c4}");
    assert_eq!(FileType::Dir.icon(), "\u{1f4c1}");
    assert_eq!(FileType::Symlink.icon(), "\u{1f517}");
    assert_eq!(FileType::Executable.icon(), "\u{2699}");
    assert_eq!(FileType::Empty.icon(), "\u{1f4ad}");
    assert_eq!(FileType::Other.icon(), "?");
}

#[test]
fn test_file_type_from_char() {
    assert_eq!(FileType::from_char('f'), Some(FileType::File));
    assert_eq!(FileType::from_char('d'), Some(FileType::Dir));
    assert_eq!(FileType::from_char('l'), Some(FileType::Symlink));
    assert_eq!(FileType::from_char('x'), Some(FileType::Executable));
    assert_eq!(FileType::from_char('e'), Some(FileType::Empty));
    assert_eq!(FileType::from_char('s'), Some(FileType::Socket));
    assert_eq!(FileType::from_char('p'), Some(FileType::Pipe));
    assert_eq!(FileType::from_char('c'), Some(FileType::CharDevice));
    assert_eq!(FileType::from_char('b'), Some(FileType::BlockDevice));
    assert_eq!(FileType::from_char('z'), None);
}

#[test]
fn test_file_type_icon_new_types() {
    assert_eq!(FileType::Socket.icon(), "\u{1f310}");
    assert_eq!(FileType::Pipe.icon(), "\u{1f4e0}");
    assert_eq!(FileType::CharDevice.icon(), "\u{2328}");
    assert_eq!(FileType::BlockDevice.icon(), "\u{1f4bd}");
    assert_eq!(FileType::Other.icon(), "?");
}

#[test]
fn test_file_type_equality() {
    assert_eq!(FileType::File, FileType::File);
    assert_ne!(FileType::File, FileType::Dir);
}

// ─── Pattern tests ────────────────────────────────────────────────────

#[test]
fn test_pattern_regex_creation() {
    let pattern = Pattern::new(r"\.rs$", SearchMode::Auto, Some(false));
    match &pattern {
        Pattern::Regex(re) => assert!(re.is_match("main.rs")),
        _ => panic!("Expected Regex variant"),
    }
}

#[test]
fn test_pattern_glob_match() {
    let pattern = Pattern::new("*.rs", SearchMode::Glob, Some(false));
    assert!(pattern.find("main.rs").is_some());
    assert!(pattern.find("main.ts").is_none());
}

#[test]
fn test_pattern_glob_match_directory() {
    let pattern = Pattern::new("src/**/*.rs", SearchMode::Glob, Some(false));
    assert!(pattern.find("src/main.rs").is_some());
}

#[test]
fn test_pattern_fixed_string() {
    let pattern = Pattern::new("README", SearchMode::Fixed, Some(true));
    assert_eq!(pattern.find("README.md"), Some((0, 6)));
    assert_eq!(pattern.find("readme.md"), None);
}

#[test]
fn test_pattern_fixed_string_case_insensitive() {
    let pattern = Pattern::new("README", SearchMode::Fixed, Some(false));
    assert_eq!(pattern.find("readme.md"), Some((0, 6)));
    assert_eq!(pattern.find("ReadMe.txt"), Some((0, 6)));
}

#[test]
fn test_pattern_smart_case() {
    // No uppercase → case-insensitive
    let pattern = Pattern::new("test", SearchMode::Auto, None);
    match &pattern {
        Pattern::Regex(re) => assert!(re.is_match("TEST")),
        _ => panic!("Expected Regex"),
    }

    // Has uppercase → case-sensitive
    let pattern = Pattern::new("Test", SearchMode::Auto, None);
    match &pattern {
        Pattern::Regex(re) => assert!(!re.is_match("test")),
        _ => panic!("Expected Regex"),
    }
}

#[test]
fn test_pattern_fallback_to_substring() {
    let pattern = Pattern::new("[abc", SearchMode::Auto, Some(true));
    match &pattern {
        Pattern::Substring(s, cs) => {
            assert_eq!(s, "[abc");
            assert!(*cs);
        }
        _ => panic!("Expected Substring variant"),
    }
}

#[test]
fn test_pattern_find_regex_match() {
    let pattern = Pattern::new(r"\d+", SearchMode::Auto, Some(false));
    assert_eq!(pattern.find("file123.txt"), Some((4, 7)));
}

#[test]
fn test_pattern_find_empty_string() {
    let pattern = Pattern::new("test", SearchMode::Fixed, Some(true));
    assert_eq!(pattern.find(""), None);
}

// ─── SizeFilter tests ─────────────────────────────────────────────────

#[test]
fn test_size_filter_parse_plus() {
    let f = SizeFilter::parse("+1M").expect("should parse");
    assert_eq!(f, SizeFilter::Min(1_000_000));
    assert!(f.matches(1_000_001));
    assert!(!f.matches(1_000_000));
}

#[test]
fn test_size_filter_parse_minus() {
    let f = SizeFilter::parse("-500k").expect("should parse");
    assert_eq!(f, SizeFilter::Max(500_000));
    assert!(f.matches(499_999));
    assert!(!f.matches(500_001));
}

#[test]
fn test_size_filter_parse_exact() {
    let f = SizeFilter::parse("100b").expect("should parse");
    assert_eq!(f, SizeFilter::Exactly(100));
    assert!(f.matches(100));
    assert!(!f.matches(101));
}

#[test]
fn test_size_filter_parse_binary_units() {
    let f = SizeFilter::parse("+1Mi").expect("should parse");
    assert_eq!(f, SizeFilter::Min(1_048_576));
}

#[test]
fn test_size_filter_parse_gigabytes() {
    let f = SizeFilter::parse("+1G").expect("should parse");
    assert_eq!(f, SizeFilter::Min(1_000_000_000));
}

#[test]
fn test_size_filter_parse_empty() {
    assert!(SizeFilter::parse("").is_none());
}

#[test]
fn test_size_filter_parse_invalid() {
    assert!(SizeFilter::parse("abc").is_none());
}

// ─── Placeholder expansion tests ──────────────────────────────────────

#[test]
fn test_expand_placeholders_full_path() {
    let path = Path::new("/home/user/file.txt");
    assert_eq!(
        expand_placeholders("cp {} {}.bak", path),
        "cp /home/user/file.txt /home/user/file.txt.bak"
    );
}

#[test]
fn test_expand_placeholders_basename() {
    let path = Path::new("/home/user/file.txt");
    assert_eq!(expand_placeholders("echo {/}", path), "echo file.txt");
}

#[test]
fn test_expand_placeholders_parent() {
    let path = Path::new("/home/user/file.txt");
    assert_eq!(expand_placeholders("ls {//}", path), "ls /home/user");
}

#[test]
fn test_expand_placeholders_without_ext() {
    let path = Path::new("/home/user/file.txt");
    assert_eq!(
        expand_placeholders("echo {.}", path),
        "echo /home/user/file"
    );
}

#[test]
fn test_expand_placeholders_basename_without_ext() {
    let path = Path::new("/home/user/file.txt");
    assert_eq!(expand_placeholders("echo {/.}", path), "echo file");
}

#[test]
fn test_expand_placeholders_no_placeholders() {
    let path = Path::new("/tmp/test.txt");
    assert_eq!(expand_placeholders("echo found", path), "echo found");
}

// ─── TimeFilter tests ────────────────────────────────────────────────

#[test]
fn test_time_filter_parse_duration_hours() {
    let result = TimeFilter::parse("1h");
    assert!(result.is_some());
    let (tf, _now) = result.unwrap();
    assert_eq!(tf, TimeFilter::Within(3600));
}

#[test]
fn test_time_filter_parse_duration_days() {
    let result = TimeFilter::parse("2d");
    assert!(result.is_some());
    let (tf, _now) = result.unwrap();
    assert_eq!(tf, TimeFilter::Within(172800));
}

#[test]
fn test_time_filter_parse_duration_minutes() {
    let result = TimeFilter::parse("30min");
    assert!(result.is_some());
    let (tf, _now) = result.unwrap();
    assert_eq!(tf, TimeFilter::Within(1800));
}

#[test]
fn test_time_filter_parse_duration_weeks() {
    let result = TimeFilter::parse("1w");
    assert!(result.is_some());
    let (tf, _now) = result.unwrap();
    assert_eq!(tf, TimeFilter::Within(604800));
}

#[test]
fn test_time_filter_parse_invalid() {
    assert!(TimeFilter::parse("").is_none());
    assert!(TimeFilter::parse("abc").is_none());
}

#[test]
fn test_time_filter_matches_within() {
    let now = SystemTime::now();
    let filter = TimeFilter::Within(3600); // within 1 hour
    let recent = now - std::time::Duration::from_secs(600); // 10 min ago
    assert!(filter.matches(recent, now));
    let old = now - std::time::Duration::from_secs(7200); // 2 hours ago
    assert!(!filter.matches(old, now));
}

#[test]
fn test_time_filter_matches_before() {
    let now = SystemTime::now();
    let filter = TimeFilter::Before(86400); // older than 1 day
    let old = now - std::time::Duration::from_secs(172800); // 2 days ago
    assert!(filter.matches(old, now));
    let recent = now - std::time::Duration::from_secs(3600); // 1 hour ago
    assert!(!filter.matches(recent, now));
}

// ─── SearchMode tests ─────────────────────────────────────────────────

#[test]
fn test_search_mode_variants() {
    assert_eq!(SearchMode::Auto as u8, 0);
    assert_eq!(SearchMode::Regex as u8, 1);
    assert_eq!(SearchMode::Glob as u8, 2);
    assert_eq!(SearchMode::Fixed as u8, 3);
}
