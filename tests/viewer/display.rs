use blazetools::viewer::display::*;

#[test]
fn test_show_all_chars_tab() {
    assert_eq!(show_all_chars("\t"), "^I");
}

#[test]
fn test_human_file_size() {
    assert_eq!(human_file_size(0), "0 B");
    assert!(human_file_size(1024).contains("KB"));
    assert!(human_file_size(1048576).contains("MB"));
}

#[test]
fn test_glob_match_exact() {
    assert!(glob_match("main.rs", "main.rs"));
    assert!(!glob_match("main.rs", "other.rs"));
}

#[test]
fn test_glob_match_wildcard() {
    assert!(glob_match("*.rs", "main.rs"));
    assert!(glob_match("*.rs", "lib.rs"));
    assert!(!glob_match("*.rs", "main.ts"));
}

#[test]
fn test_cache_action() {
    assert!(handle_cache("build").is_ok());
    assert!(handle_cache("clear").is_ok());
    assert!(handle_cache("invalid").is_err());
}
