//! Entry point for the `blaze` binary.
//!
//! This file MUST remain thin — all business logic lives in `lib.rs`
//! and its sub-modules so it can be unit-tested.

fn main() {
    if let Err(e) = blazetools::run() {
        eprintln!("Error: {e:#}");
        std::process::exit(1);
    }
}
