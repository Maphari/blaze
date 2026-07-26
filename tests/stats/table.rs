use blazetools::stats::table::print_table;
use tokei::{Language, LanguageType};

#[test]
fn test_table_output_format() {
    let lang_type = LanguageType::Rust;
    let mut lang = Language::new();
    lang.code = 50;
    lang.comments = 20;
    lang.blanks = 10;
    let mut report = tokei::Report::new(std::path::PathBuf::from("test.rs"));
    report.stats = tokei::CodeStats::new();
    lang.reports.push(report);

    let sorted = vec![(&lang_type, &lang)];
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = print_table(&sorted, false);
    }));
    assert!(result.is_ok());
}

#[test]
fn test_table_with_files_output() {
    let lang_type = LanguageType::Rust;
    let mut lang = Language::new();
    lang.code = 50;
    lang.comments = 20;
    lang.blanks = 10;
    let mut stats = tokei::CodeStats::new();
    stats.blanks = 2;
    stats.code = 15;
    stats.comments = 5;
    let mut report = tokei::Report::new(std::path::PathBuf::from("src/main.rs"));
    report.stats = stats;
    lang.reports.push(report);

    let sorted = vec![(&lang_type, &lang)];
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = print_table(&sorted, true);
    }));
    assert!(result.is_ok());
}
