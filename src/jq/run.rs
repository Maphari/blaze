//! Orchestrator for `blaze jq`.
//!
//! Parses CLI arguments, reads JSON input (from stdin or files), applies
//! a jq filter via `jaq-core`, and formats the output.

use std::io::Read;
use std::rc::Rc;

use anyhow::{Context, Result};
use clap::Parser;
use jaq_core::load::{Arena, File, Loader};
use jaq_core::{data, unwrap_valr, Compiler, Ctx, Vars};
use jaq_json::Val;

use crate::jq::cli::JqArgs;

/// Run `blaze jq` with arguments parsed from the environment.
pub fn run() -> Result<()> {
    let args = JqArgs::parse();
    run_with_args(args)
}

/// Run `blaze jq` with already-parsed arguments.
pub fn run_with_args(args: JqArgs) -> Result<()> {
    // Read JSON input from files or stdin (skip if --null-input)
    let input_val = if args.null_input {
        Val::Null
    } else {
        let input = if args.files.is_empty() {
            read_stdin()?
        } else {
            let mut content = String::new();
            std::fs::File::open(&args.files[0])
                .with_context(|| format!("Failed to open '{}'", args.files[0]))?
                .read_to_string(&mut content)?;
            content
        };

        // Parse input JSON — slurp mode reads all values into an array
        if args.slurp {
            let values: Vec<Val> = jaq_json::read::parse_many(input.as_bytes())
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| anyhow::anyhow!("Failed to parse JSON values: {e}"))?;
            Val::Arr(Rc::new(values))
        } else {
            jaq_json::read::parse_single(input.as_bytes())
                .map_err(|e| anyhow::anyhow!("Failed to parse JSON: {}", e))?
        }
    };

    // Set up jq definitions and functions
    let defs = jaq_core::defs()
        .chain(jaq_std::defs())
        .chain(jaq_json::defs());
    let funs = jaq_core::funs()
        .chain(jaq_std::funs())
        .chain(jaq_json::funs());

    // Load and parse the filter
    let loader = Loader::new(defs);
    let arena = Arena::default();
    let program = File {
        code: args.filter.as_str(),
        path: (),
    };
    let modules = loader
        .load(&arena, program)
        .map_err(|e| anyhow::anyhow!("Failed to parse filter '{}': {:?}", args.filter, e))?;

    // Compile the filter
    let filter = Compiler::default()
        .with_funs(funs)
        .compile(modules)
        .map_err(|e| anyhow::anyhow!("Failed to compile filter: {:?}", e))?;

    // Create execution context
    let ctx = Ctx::<data::JustLut<Val>>::new(&filter.lut, Vars::new([]));

    // Run the filter and collect results
    let output_values: Vec<Result<String>> = filter
        .id
        .run((ctx, input_val))
        .map(unwrap_valr)
        .map(|result| match result {
            Ok(val) => Ok(val_to_string(&val, &args)),
            Err(e) => Err(anyhow::anyhow!("Filter execution error: {e}")),
        })
        .collect();

    // Print results
    for (i, result) in output_values.iter().enumerate() {
        if i > 0 && !args.compact_output {
            println!();
        }
        match result {
            Ok(s) => println!("{s}"),
            Err(e) => {
                if args.monochrome {
                    eprintln!("Error: {e}");
                } else {
                    eprintln!("\x1b[31mError:\x1b[0m {e}");
                }
            }
        }
    }

    Ok(())
}

/// Convert a jaq Val to a string according to CLI flags.
pub fn val_to_string(val: &Val, args: &JqArgs) -> String {
    if args.raw_output {
        raw_string(val)
    } else if args.compact_output {
        compact_json(val)
    } else {
        pretty_json(val)
    }
}

/// Extract a raw string value for `-r` output.
pub fn raw_string(val: &Val) -> String {
    match val {
        Val::TStr(b) | Val::BStr(b) => String::from_utf8_lossy(b).into_owned(),
        Val::Num(_) => val.to_string(),
        Val::Bool(b) => b.to_string(),
        Val::Null => String::new(),
        _ => compact_json(val),
    }
}

/// Produce compact (single-line) JSON.
pub fn compact_json(val: &Val) -> String {
    let mut out = String::new();
    write_compact(&mut out, val);
    out
}

/// Recursively write compact JSON.
fn write_compact(out: &mut String, val: &Val) {
    match val {
        Val::TStr(b) | Val::BStr(b) => {
            let s = String::from_utf8_lossy(b);
            out.push_str(&json_escape(&s));
        }
        Val::Num(_) => {
            use std::fmt::Write;
            write!(out, "{val}").unwrap();
        }
        Val::Bool(b) => {
            out.push_str(if *b { "true" } else { "false" });
        }
        Val::Null => {
            out.push_str("null");
        }
        Val::Arr(arr) => {
            out.push('[');
            for (i, item) in arr.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_compact(out, item);
            }
            out.push(']');
        }
        Val::Obj(map) => {
            out.push('{');
            // Collect keys that are strings, sort by their string value
            let mut entries: Vec<(String, &Val)> = map
                .iter()
                .filter_map(|(k, v)| {
                    let key_str = match k {
                        Val::TStr(b) | Val::BStr(b) => {
                            Some(String::from_utf8_lossy(b).into_owned())
                        }
                        _ => None,
                    };
                    key_str.map(|s| (s, v))
                })
                .collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            for (i, (key, value)) in entries.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&json_escape(key));
                out.push(':');
                write_compact(out, value);
            }
            out.push('}');
        }
    }
}

/// Produce pretty-printed JSON with 2-space indentation.
pub fn pretty_json(val: &Val) -> String {
    let mut out = String::new();
    write_pretty(&mut out, val, 0);
    out
}

/// Recursively write pretty-printed JSON.
fn write_pretty(out: &mut String, val: &Val, indent: usize) {
    match val {
        Val::TStr(b) | Val::BStr(b) => {
            let s = String::from_utf8_lossy(b);
            out.push_str(&json_escape(&s));
        }
        Val::Num(_) => {
            use std::fmt::Write;
            write!(out, "{val}").unwrap();
        }
        Val::Bool(b) => {
            out.push_str(if *b { "true" } else { "false" });
        }
        Val::Null => {
            out.push_str("null");
        }
        Val::Arr(arr) => {
            if arr.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push_str("[\n");
            for (i, item) in arr.iter().enumerate() {
                out.push_str(&" ".repeat(indent + 2));
                write_pretty(out, item, indent + 2);
                if i < arr.len() - 1 {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(&" ".repeat(indent));
            out.push(']');
        }
        Val::Obj(map) => {
            if map.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{\n");
            let mut entries: Vec<(String, &Val)> = map
                .iter()
                .filter_map(|(k, v)| {
                    let key_str = match k {
                        Val::TStr(b) | Val::BStr(b) => {
                            Some(String::from_utf8_lossy(b).into_owned())
                        }
                        _ => None,
                    };
                    key_str.map(|s| (s, v))
                })
                .collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            for (i, (key, value)) in entries.iter().enumerate() {
                out.push_str(&" ".repeat(indent + 2));
                out.push_str(&json_escape(key));
                out.push_str(": ");
                write_pretty(out, value, indent + 2);
                if i < entries.len() - 1 {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(&" ".repeat(indent));
            out.push('}');
        }
    }
}

/// JSON-escape a string, producing a quoted JSON string.
pub fn json_escape(s: &str) -> String {
    // Use serde_json to properly escape and quote the string
    serde_json::to_string(s).unwrap_or_else(|_| format!("\"{s}\""))
}

/// Read stdin to a string.
fn read_stdin() -> Result<String> {
    let mut content = String::new();
    std::io::stdin()
        .read_to_string(&mut content)
        .context("Failed to read stdin")?;
    Ok(content)
}
