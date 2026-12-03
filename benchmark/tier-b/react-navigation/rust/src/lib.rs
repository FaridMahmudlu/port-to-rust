//! Port of two leaf modules of `@react-navigation/core`'s deep-linking code:
//! `getPatternParts` (route-pattern tokenizer) and `queryString`
//! (`parse`/`stringify`). Both work on UTF-16 code units, as the JavaScript
//! does (`path[i]`, `query.length`), so lone surrogates and astral characters
//! behave the same.

mod pattern;
mod query;

pub use pattern::{get_pattern_parts, Part, Repeat};
pub use query::{decode, encode, parse, stringify, Value};

/// ASCII to UTF-16.
pub(crate) fn u(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}
