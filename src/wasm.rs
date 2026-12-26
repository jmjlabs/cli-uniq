use std::io::Cursor;

use wasm_bindgen::prelude::*;

use crate::{UniqOptions, uniq_stream};

/// Filters or counts adjacent duplicate lines.
#[wasm_bindgen]
pub fn run_uniq(
    input: &str,
    count: bool,
    repeated_only: bool,
    unique_only: bool,
    ignore_case: bool,
) -> String {
    let opts = UniqOptions {
        count,
        repeated_only,
        unique_only,
        ignore_case,
    };
    let mut out = Vec::new();
    let _ = uniq_stream(Cursor::new(input.as_bytes()), &mut out, opts);
    String::from_utf8_lossy(&out).into_owned()
}
