//! Node-API binding for `rn-linking-core`.
//!
//! Crossing N-API costs about as much per created value as V8's own work on
//! these short strings, so results are returned flat:
//! - integers go into an `Int32Array` the shim allocates once and passes in
//!   (writing into JS-owned memory is cheap; a typed array over Rust-owned
//!   memory is not: its finalizer doubled the cost of a call),
//! - strings come back as one concatenated string the shim slices.
//!
//! Both functions return `None`/`-1` when `out` is too small; `out[0]` then
//! holds the size needed and the shim retries with a larger array. The shim
//! (`harness/make_shim.mjs`) rebuilds the JavaScript objects (key order,
//! absent vs. undefined, null-prototype records) itself.

use napi::bindgen_prelude::{Either, Int32Array, Utf16String};
use napi_derive::napi;
use rn_linking_core::{get_pattern_parts, parse, stringify, Repeat, Value};

fn too_small(out: &mut [i32], needed: usize) -> bool {
    if out.len() >= needed {
        return false;
    }
    if let Some(first) = out.first_mut() {
        *first = needed as i32;
    }
    true
}

/// Writes five ints per part to `out`: segment start, segment length, name
/// length (-1: no name), pattern length (-1: no pattern), flags (1 optional,
/// 2 zero-or-more, 4 one-or-more). Returns the number of ints written.
#[napi(js_name = "getPatternParts")]
pub fn get_pattern_parts_js(path: Utf16String, mut out: Int32Array) -> napi::Result<i32> {
    let parts = get_pattern_parts(&path)
        .map_err(|m| napi::Error::from_reason(String::from_utf16_lossy(&m)))?;
    // SAFETY: the call is synchronous on the JS thread, so nothing else
    // touches the array while this slice lives.
    let out: &mut [i32] = unsafe { out.as_mut() };
    if too_small(out, parts.len() * 5) {
        return Ok(-1);
    }
    let len = |v: &Option<Vec<u16>>| v.as_ref().map_or(-1, |v| v.len() as i32);
    for (i, p) in parts.iter().enumerate() {
        let flags = i32::from(p.optional)
            | match p.repeat {
                None => 0,
                Some(Repeat::ZeroOrMore) => 2,
                Some(Repeat::OneOrMore) => 4,
            };
        out[i * 5..i * 5 + 5].copy_from_slice(&[
            p.start as i32,
            p.segment.len() as i32,
            len(&p.name),
            len(&p.pattern),
            flags,
        ]);
    }
    Ok((parts.len() * 5) as i32)
}

/// Returns every key and value concatenated; `out` gets the entry count,
/// then per entry its value count, the key length, and each value's length
/// (-1 for a key without `=`).
#[napi(js_name = "parse")]
pub fn parse_js(query: Utf16String, mut out: Int32Array) -> Option<Utf16String> {
    let entries = parse(&query);
    // SAFETY: the call is synchronous on the JS thread, so nothing else
    // touches the array while this slice lives.
    let out: &mut [i32] = unsafe { out.as_mut() };
    let needed = 1 + entries.iter().map(|(_, v)| 2 + v.len()).sum::<usize>();
    if too_small(out, needed) {
        return None;
    }
    let mut text = Vec::with_capacity(query.len());
    let mut n = 0;
    out[n] = entries.len() as i32;
    n += 1;
    for (k, values) in entries {
        out[n] = values.len() as i32;
        out[n + 1] = k.len() as i32;
        n += 2;
        text.extend(k);
        for v in values {
            out[n] = v.as_ref().map_or(-1, |v| v.len() as i32);
            n += 1;
            text.extend(v.unwrap_or_default());
        }
    }
    Some(Utf16String::from(text))
}

/// `values[i]`: null, a string, or the array's elements as `forEach` visits
/// them. `null` back means a lone surrogate (the shim runs the original).
#[napi(js_name = "stringify")]
pub fn stringify_js(
    keys: Vec<Utf16String>,
    values: Vec<Option<Either<Utf16String, Vec<Utf16String>>>>,
) -> Option<Utf16String> {
    let entries: Vec<(Vec<u16>, Value)> = keys
        .into_iter()
        .zip(values)
        .map(|(k, v)| {
            let v = match v {
                None => Value::Null,
                Some(Either::A(s)) => Value::Str(s.to_vec()),
                Some(Either::B(l)) => Value::List(l.into_iter().map(|s| s.to_vec()).collect()),
            };
            (k.to_vec(), v)
        })
        .collect();
    stringify(&entries).map(Utf16String::from)
}
