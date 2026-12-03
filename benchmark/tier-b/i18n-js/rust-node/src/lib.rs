//! Node-API binding for `i18n-numbers-core`. The shim reads and type-checks the
//! options; a `null` result means "not modeled, run the original JavaScript",
//! and an error carries the message the JavaScript would throw.

use i18n_numbers_core::{format_number, number_to_delimited, FormatOptions, Input, Outcome};
use napi::bindgen_prelude::Either;
use napi::{Error, Result, Status};
use napi_derive::napi;

fn input(v: Either<f64, String>) -> Input {
    match v {
        Either::A(n) => Input::Number(n),
        Either::B(s) => Input::Str(s),
    }
}

fn finish(r: std::result::Result<String, Outcome>) -> Result<Option<String>> {
    match r {
        Ok(s) => Ok(Some(s)),
        Err(Outcome::Fallback) => Ok(None),
        Err(Outcome::Throw(m)) => Err(Error::new(Status::GenericFailure, m)),
    }
}

#[napi(js_name = "formatNumber")]
#[allow(clippy::too_many_arguments)]
pub fn format_number_js(
    value: Either<f64, String>,
    raise: bool,
    precision: Option<f64>,
    significant: bool,
    round_mode: String,
    format: Option<String>,
    negative_format: Option<String>,
    delimiter: String,
    separator: Option<String>,
    strip_insignificant_zeros: bool,
    unit: String,
) -> Result<Option<String>> {
    let o = FormatOptions {
        raise,
        precision,
        significant,
        round_mode,
        format,
        negative_format,
        delimiter,
        separator,
        strip_insignificant_zeros,
        unit,
    };
    finish(format_number(&input(value), &o))
}

#[napi(js_name = "numberToDelimited")]
pub fn number_to_delimited_js(
    value: Either<f64, String>,
    raise: bool,
    delimiter: String,
    separator: String,
) -> Result<Option<String>> {
    finish(number_to_delimited(
        &input(value),
        raise,
        &delimiter,
        &separator,
    ))
}
