use blazetools::viewer::syntax::SyntaxHighlighter;

#[test]
fn test_new_with_valid_theme() {
    let hs = SyntaxHighlighter::new("InspiredGitHub", 4);
    assert!(hs.is_ok());
}

#[test]
fn test_new_with_invalid_theme() {
    let hs = SyntaxHighlighter::new("NonExistentThemeXYZ", 4);
    assert!(hs.is_err());
    let err = format!("{}", hs.unwrap_err());
    assert!(err.contains("Unknown theme"));
}

#[test]
fn test_highlight_rust_code() {
    let hs = SyntaxHighlighter::new("InspiredGitHub", 4).unwrap();
    let highlighted = hs.highlight_line("fn main() {}", "rs");
    // Should contain ANSI escape codes (starting with \\u{1b}[...)
    assert!(
        highlighted.contains('\u{1b}'),
        "highlighted output should contain ANSI codes"
    );
    // Should still contain the original text (ANSI codes wrap around it)
    assert!(
        highlighted.contains("main"),
        "output should contain original text"
    );
}

#[test]
fn test_highlight_unknown_language_falls_back() {
    let hs = SyntaxHighlighter::new("InspiredGitHub", 4).unwrap();
    // Plain text fallback should still produce output
    let highlighted = hs.highlight_line("hello world", "nonexistent_lang_xyz");
    assert!(highlighted.contains("hello"));
}

#[test]
fn test_list_themes() {
    let themes = SyntaxHighlighter::list_themes().unwrap();
    assert!(!themes.is_empty(), "should have at least one theme");
    assert!(
        themes.contains(&"InspiredGitHub".to_string()),
        "should contain InspiredGitHub"
    );
}

#[test]
fn test_list_languages() {
    let languages = SyntaxHighlighter::list_languages().unwrap();
    assert!(!languages.is_empty(), "should have at least one language");
    let all_names: String = languages.join(" ");
    assert!(all_names.contains("Rust"), "should contain Rust");
}
