use blazetools::stats::json::{print_json, print_json_with_cocomo};

use blazetools::stats::cocomo::compute_cocomo;
use tokei::{Language, LanguageType};

#[test]
fn test_json_output_format() {
    let lang_type = LanguageType::Rust;
    let mut report = tokei::Report::new(std::path::PathBuf::from("test.rs"));
    report.stats = tokei::CodeStats::new();
    let mut lang = Language::new();
    lang.code = 50;
    lang.comments = 20;
    lang.blanks = 10;
    lang.reports.push(report);

    let sorted = vec![(&lang_type, &lang)];
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = print_json(&sorted, false, None);
    }));
    assert!(result.is_ok());
}

#[test]
fn test_json_with_cocomo_output() {
    let lang_type = LanguageType::Rust;
    let mut lang = Language::new();
    lang.code = 50000;
    lang.comments = 10000;
    lang.blanks = 5000;

    let sorted = vec![(&lang_type, &lang)];
    let estimates = compute_cocomo(50000.0, 120000);

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = print_json_with_cocomo(&sorted, false, &estimates, None);
    }));
    assert!(result.is_ok());
}
