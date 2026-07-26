use blazetools::jq::cli::JqArgs;
use blazetools::jq::run::{compact_json, json_escape, pretty_json, raw_string, val_to_string};
use clap::Parser;
use jaq_json::Val;
use std::rc::Rc;

fn str_val(s: &str) -> Val {
    Val::from(s.to_string())
}

fn num_val(i: isize) -> Val {
    Val::Num(jaq_json::Num::Int(i))
}

#[test]
fn test_json_escape() {
    assert_eq!(json_escape("hello"), r#""hello""#);
    assert_eq!(json_escape("hello\nworld"), r#""hello\nworld""#);
    assert_eq!(json_escape(""), r#""""#);
}

#[test]
fn test_compact_json_str() {
    let val = str_val("hello");
    assert_eq!(compact_json(&val), r#""hello""#);
}

#[test]
fn test_compact_json_num() {
    let val = num_val(42);
    assert_eq!(compact_json(&val), "42");
}

#[test]
fn test_compact_json_bool() {
    assert_eq!(compact_json(&Val::Bool(true)), "true");
    assert_eq!(compact_json(&Val::Bool(false)), "false");
}

#[test]
fn test_compact_json_null() {
    assert_eq!(compact_json(&Val::Null), "null");
}

#[test]
fn test_compact_json_array() {
    let val = Val::Arr(Rc::new(vec![num_val(1), num_val(2), num_val(3)]));
    assert_eq!(compact_json(&val), "[1,2,3]");
}

#[test]
fn test_pretty_json_simple() {
    let val = str_val("test");
    assert_eq!(pretty_json(&val), r#""test""#);
}

#[test]
fn test_pretty_json_array() {
    let val = Val::Arr(Rc::new(vec![num_val(1), num_val(2)]));
    assert_eq!(pretty_json(&val), "[\n  1,\n  2\n]");
}

#[test]
fn test_raw_string_str() {
    let val = str_val("hello");
    assert_eq!(raw_string(&val), "hello");
}

#[test]
fn test_raw_string_null() {
    assert_eq!(raw_string(&Val::Null), "");
}

#[test]
fn test_val_to_string_raw() {
    let args = JqArgs::try_parse_from(["blaze", "-r", "."]).unwrap();
    let val = str_val("hello");
    assert_eq!(val_to_string(&val, &args), "hello");
}

#[test]
fn test_val_to_string_compact() {
    let args = JqArgs::try_parse_from(["blaze", "-c", "."]).unwrap();
    let arr = Val::Arr(Rc::new(vec![num_val(1), num_val(2)]));
    assert_eq!(val_to_string(&arr, &args), "[1,2]");
}

#[test]
fn test_val_object_compact() {
    let entries: Vec<(Val, Val)> = vec![
        (str_val("name"), str_val("test")),
        (str_val("value"), num_val(42)),
    ];
    let val = Val::obj(entries.into_iter().collect());
    let compact = compact_json(&val);
    assert!(compact.contains("\"name\""));
    assert!(compact.contains("\"value\""));
    assert!(compact.contains("\"test\""));
    assert!(compact.contains("42"));
}

#[test]
fn test_val_object_pretty() {
    let entries: Vec<(Val, Val)> = vec![
        (str_val("name"), str_val("test")),
        (str_val("value"), num_val(42)),
    ];
    let val = Val::obj(entries.into_iter().collect());
    let pretty = pretty_json(&val);
    assert!(pretty.contains("\"name\""));
    assert!(pretty.contains("\"value\""));
    assert!(pretty.contains("\"test\""));
    assert!(pretty.contains("42"));
}

#[test]
fn test_empty_array() {
    let val = Val::Arr(Rc::new(vec![]));
    assert_eq!(compact_json(&val), "[]");
    assert_eq!(pretty_json(&val), "[]");
}

#[test]
fn test_empty_object() {
    let val = Val::obj(Default::default());
    assert_eq!(compact_json(&val), "{}");
    assert_eq!(pretty_json(&val), "{}");
}

#[test]
fn test_nested_structure() {
    let inner_entries: Vec<(Val, Val)> = vec![(str_val("x"), num_val(1))];
    let inner = Val::obj(inner_entries.into_iter().collect());
    let outer_entries: Vec<(Val, Val)> =
        vec![(str_val("data"), inner), (str_val("flag"), Val::Bool(true))];
    let val = Val::obj(outer_entries.into_iter().collect());
    let _compact = compact_json(&val);
}
