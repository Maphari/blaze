use blazetools::viewer::config::ViewerConfig;
use blazetools::viewer::printer::*;

fn make_config(numbers: bool, grid: bool, header: bool, changes: bool, snip: bool) -> ViewerConfig {
    ViewerConfig {
        files: vec![],
        language: None,
        theme: "Monokai Extended".to_string(),
        style_components: {
            let mut v = vec![];
            if numbers {
                v.push("numbers".to_string());
            }
            if grid {
                v.push("grid".to_string());
            }
            if header {
                v.push("header".to_string());
            }
            if changes {
                v.push("changes".to_string());
            }
            if snip {
                v.push("snip".to_string());
            }
            v
        },
        line_range: None,
        highlight_line: None,
        show_all: false,
        use_pager: false,
        pager_command: None,
        tab_width: 4,
        wrap: false,
        is_piped: false,
        color_always: false,
        file_name: None,
        squeeze_blank: false,
        binary_as_text: false,
        use_unicode_notation: false,
        map_syntax: vec![],
        diff: false,
        diff_context: 3,
        snip,
    }
}

#[test]
fn test_format_line_with_all_decorations() {
    let config = make_config(true, true, true, true, false);
    let printer = Printer::new(&config);
    let result = printer.format_line("hello", 1, false, 100, ' ');
    assert!(result.contains("hello"));
    assert!(result.contains("1"));
    assert!(result.contains("│"));
}

#[test]
fn test_format_line_continuation() {
    let config = make_config(true, true, false, false, false);
    let printer = Printer::new(&config);
    let result = printer.format_line("cont", 5, true, 100, ' ');
    assert!(
        !result.contains("5"),
        "continuation should not show line number"
    );
}

#[test]
fn test_format_line_plain() {
    let config = make_config(false, false, false, false, false);
    let printer = Printer::new(&config);
    assert_eq!(printer.format_line("plain", 42, false, 100, ' '), "plain");
}

#[test]
fn test_format_line_with_git_marker() {
    let config = make_config(false, false, false, true, false);
    let printer = Printer::new(&config);
    let result = printer.format_line("modified", 10, false, 100, '+');
    assert!(result.starts_with('+'));
}

#[test]
fn test_expand_tabs() {
    let config = make_config(false, false, false, false, false);
    let printer = Printer::new(&config);
    assert_eq!(printer.expand_tabs("\thello"), "    hello");
}
