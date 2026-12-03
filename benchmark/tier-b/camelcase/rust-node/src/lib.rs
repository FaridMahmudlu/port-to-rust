//! Node-API binding for `camelcase-core`. The shim (`harness/make_shim.mjs`)
//! reads the options, decides the locale is root casing, and passes a string
//! or an array of strings (holes already dropped); other calls stay in the
//! original JavaScript.

use camelcase_core::{camel_case, camel_case_array, from_utf16, to_utf16, Options};
use napi::bindgen_prelude::{Either, Utf16String};
use napi_derive::napi;

#[napi(js_name = "camelCase")]
pub fn camel_case_js(
    input: Either<Utf16String, Vec<Utf16String>>,
    pascal_case: bool,
    preserve_consecutive_uppercase: bool,
    capitalize_after_number: bool,
) -> Utf16String {
    let o = Options {
        pascal_case,
        preserve_consecutive_uppercase,
        capitalize_after_number,
    };
    let out = match input {
        Either::A(s) => camel_case(&from_utf16(&s), o),
        Either::B(v) => camel_case_array(&v.iter().map(|s| from_utf16(s)).collect::<Vec<_>>(), o),
    };
    Utf16String::from(to_utf16(&out))
}
