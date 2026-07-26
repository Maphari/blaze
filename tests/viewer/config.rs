use blazetools::viewer::config::parse_range;

#[test]
fn test_parse_range_start_only() {
    assert_eq!(parse_range("10"), Some((10, None)));
}

#[test]
fn test_parse_range_start_end() {
    assert_eq!(parse_range("10:20"), Some((10, Some(20))));
}

#[test]
fn test_parse_range_empty() {
    assert_eq!(parse_range(""), None);
}
