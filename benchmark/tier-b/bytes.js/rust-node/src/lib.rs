//! Node-API binding for `bytes-core`. The shim (`harness/make_shim.js`) calls
//! these only with arguments whose types it has checked; everything else goes
//! to the original JavaScript.

use bytes_core::FormatOptions;
use napi::bindgen_prelude::Utf16String;
use napi::{Error, Result, Status};
use napi_derive::napi;

/// `format(value, options)` with the options already read and type-checked.
/// A `toFixed` RangeError comes back as an error with reason `RangeError`;
/// the shim rethrows it as a JavaScript RangeError.
#[napi(js_name = "format")]
pub fn format_bytes(
    value: f64,
    thousands_separator: Option<Utf16String>,
    unit_separator: Option<Utf16String>,
    decimal_places: Option<f64>,
    fixed_decimals: bool,
    unit: Option<Utf16String>,
) -> Result<Option<Utf16String>> {
    // The shim passes `null` for empty strings: no conversion at all.
    let o = FormatOptions {
        thousands_separator: thousands_separator.as_deref().unwrap_or_default(),
        unit_separator: unit_separator.as_deref().unwrap_or_default(),
        decimal_places,
        fixed_decimals,
        unit: unit.as_deref().unwrap_or_default(),
    };
    match bytes_core::format(value, &o) {
        Ok(s) => Ok(s.map(Utf16String::from)),
        Err(_) => Err(Error::new(Status::GenericFailure, "RangeError")),
    }
}

/// `parse(string)`; `null` when nothing parses.
#[napi(js_name = "parse")]
pub fn parse_bytes(s: Utf16String) -> Option<f64> {
    bytes_core::parse(&s)
}
