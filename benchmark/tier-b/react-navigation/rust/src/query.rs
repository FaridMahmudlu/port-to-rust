//! `queryString.parse` / `queryString.stringify` and their `decode`/`encode`.

use std::collections::HashMap;

/// A value given to `stringify`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Null,
    Str(Vec<u16>),
    /// Array elements as `forEach` visits them (holes already skipped).
    List(Vec<Vec<u16>>),
}

/// `String.prototype.trim`'s set: WhiteSpace and LineTerminator. Not
/// Rust's `char::is_whitespace` (that has U+0085 and lacks U+FEFF).
fn is_js_space(c: u16) -> bool {
    matches!(c, 0x09..=0x0D | 0x20 | 0xA0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF)
}

fn hex(c: u16) -> Option<u8> {
    char::from_u32(u32::from(c))
        .and_then(|c| c.to_digit(16))
        .map(|d| d as u8)
}

/// `%XY` at `i`, as a byte.
fn byte_at(s: &[u16], i: usize) -> Option<u8> {
    if s.get(i) != Some(&u16::from(b'%')) {
        return None;
    }
    Some(hex(*s.get(i + 1)?)? << 4 | hex(*s.get(i + 2)?)?)
}

fn push_utf8(out: &mut Vec<u16>, bytes: &[u8]) -> bool {
    match std::str::from_utf8(bytes) {
        Ok(t) => {
            out.extend(t.encode_utf16());
            true
        }
        Err(_) => false,
    }
}

/// `decodeURIComponent(s)`; `None` where it throws `URIError`.
fn decode_uri_component(s: &[u16]) -> Option<Vec<u16>> {
    let mut out = Vec::with_capacity(s.len());
    let mut k = 0;
    while k < s.len() {
        if s[k] != u16::from(b'%') {
            out.push(s[k]);
            k += 1;
            continue;
        }
        let b = byte_at(s, k)?;
        k += 3;
        if b & 0x80 == 0 {
            out.push(u16::from(b));
            continue;
        }
        let n = b.leading_ones() as usize;
        if n == 1 || n > 4 {
            return None;
        }
        let mut octets = vec![b];
        for _ in 1..n {
            let c = byte_at(s, k)?;
            if c & 0xC0 != 0x80 {
                return None;
            }
            octets.push(c);
            k += 3;
        }
        // from_utf8 rejects overlong forms, surrogates and > U+10FFFF, as the
        // spec's "valid UTF-8 encoding of a Unicode code point" does.
        if !push_utf8(&mut out, &octets) {
            return None;
        }
    }
    Some(out)
}

/// Length of the well-formed UTF-8 sequence `ENCODED_UTF8` matches at `i`.
fn encoded_utf8_at(s: &[u16], i: usize) -> Option<Vec<u8>> {
    let b0 = byte_at(s, i)?;
    let (n, lo, hi) = match b0 {
        0x00..=0x7F => (1, 0, 0),
        0xC2..=0xDF => (2, 0x80, 0xBF),
        0xE0 => (3, 0xA0, 0xBF),
        0xE1..=0xEC | 0xEE | 0xEF => (3, 0x80, 0xBF),
        0xED => (3, 0x80, 0x9F),
        0xF0 => (4, 0x90, 0xBF),
        0xF1..=0xF3 => (4, 0x80, 0xBF),
        0xF4 => (4, 0x80, 0x8F),
        _ => return None,
    };
    let mut bytes = vec![b0];
    for j in 1..n {
        let b = byte_at(s, i + 3 * j)?;
        let (l, h) = if j == 1 { (lo, hi) } else { (0x80, 0xBF) };
        if !(l..=h).contains(&b) {
            return None;
        }
        bytes.push(b);
    }
    Some(bytes)
}

/// `decode(value)`: `decodeURIComponent`, or on `URIError` only the
/// well-formed `%XX` UTF-8 sequences, the rest kept as written.
pub fn decode(value: &[u16]) -> Vec<u16> {
    if !value.contains(&u16::from(b'%')) {
        return value.to_vec();
    }
    if let Some(d) = decode_uri_component(value) {
        return d;
    }
    let mut out = Vec::with_capacity(value.len());
    let mut i = 0;
    while i < value.len() {
        if let Some(bytes) = encoded_utf8_at(value, i) {
            push_utf8(&mut out, &bytes);
            i += 3 * bytes.len();
        } else {
            out.push(value[i]);
            i += 1;
        }
    }
    out
}

fn is_plain(c: u16) -> bool {
    c < 0x80 && (c as u8).is_ascii_alphanumeric() || matches!(c, 0x5F | 0x2E | 0x7E | 0x2D)
}

/// `encode(value)`: every code point except `A-Za-z0-9_.~-` as uppercase
/// `%XX` UTF-8. `None` for a lone surrogate (`encodeURIComponent` throws).
pub fn encode(value: &[u16]) -> Option<Vec<u16>> {
    if value.iter().all(|&c| is_plain(c)) {
        return Some(value.to_vec());
    }
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = Vec::with_capacity(value.len() * 3);
    for c in char::decode_utf16(value.iter().copied()) {
        let c = c.ok()?;
        if c.is_ascii() && is_plain(c as u16) {
            out.push(c as u16);
            continue;
        }
        let mut buf = [0u8; 4];
        for &b in c.encode_utf8(&mut buf).as_bytes() {
            out.extend([
                u16::from(b'%'),
                u16::from(HEX[usize::from(b >> 4)]),
                u16::from(HEX[usize::from(b & 15)]),
            ]);
        }
    }
    Some(out)
}

/// `parse(query)`: keys in first-seen order, each with its values in order
/// (`None` for a key without `=`). One value is a plain value in the
/// JavaScript result, several are an array.
pub type Parsed = Vec<(Vec<u16>, Vec<Option<Vec<u16>>>)>;

pub fn parse(query: &[u16]) -> Parsed {
    let start = query
        .iter()
        .position(|&c| !is_js_space(c))
        .unwrap_or(query.len());
    let end = query
        .iter()
        .rposition(|&c| !is_js_space(c))
        .map_or(start, |e| e + 1);
    let mut q = &query[start..end.max(start)];
    if q.first().is_some_and(|&c| matches!(c, 0x3F | 0x23 | 0x26)) {
        q = &q[1..];
    }
    let amp = u16::from(b'&');
    let mut out: Parsed = Vec::new();
    let mut index_of: HashMap<Vec<u16>, usize> = HashMap::new();
    let mut start = 0;
    while start < q.len() {
        if q[start] == amp {
            start += 1;
            continue;
        }
        let end = q[start..]
            .iter()
            .position(|&c| c == amp)
            .map_or(q.len(), |e| start + e);
        let part: Vec<u16> = q[start..end]
            .iter()
            .map(|&c| {
                if c == u16::from(b'+') {
                    u16::from(b' ')
                } else {
                    c
                }
            })
            .collect();
        let sep = part.iter().position(|&c| c == u16::from(b'='));
        let (key, value) = match sep {
            None => (decode(&part), None),
            Some(s) => (decode(&part[..s]), Some(decode(&part[s + 1..]))),
        };
        match index_of.get(&key) {
            Some(&i) => out[i].1.push(value),
            None => {
                index_of.insert(key.clone(), out.len());
                out.push((key, vec![value]));
            }
        }
        start = end + 1;
    }
    out
}

/// `stringify(params)` over `Object.entries(params)`; `None` if a string
/// holds a lone surrogate (the JavaScript throws `URIError`).
pub fn stringify(entries: &[(Vec<u16>, Value)]) -> Option<Vec<u16>> {
    let mut parts: Vec<Vec<u16>> = Vec::new();
    for (key, value) in entries {
        match value {
            Value::List(items) => {
                if items.is_empty() {
                    continue;
                }
                let k = encode(key)?;
                for item in items {
                    let mut p = k.clone();
                    p.push(u16::from(b'='));
                    p.extend(encode(item)?);
                    parts.push(p);
                }
            }
            Value::Null => {
                let k = encode(key)?;
                if !k.is_empty() {
                    parts.push(k);
                }
            }
            Value::Str(v) => {
                let mut p = encode(key)?;
                p.push(u16::from(b'='));
                p.extend(encode(v)?);
                parts.push(p);
            }
        }
    }
    Some(parts.join(&u16::from(b'&')))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::u;

    fn s(v: &[u16]) -> String {
        String::from_utf16_lossy(v)
    }

    #[test]
    fn decoding() {
        assert_eq!(s(&decode(&u("a%20b"))), "a b");
        assert_eq!(
            s(&decode(&u("%E2%82%AC%zz%C3%A9%FF"))),
            "\u{20ac}%zz\u{e9}%FF"
        );
        assert_eq!(s(&decode(&u("%e2%82%ac"))), "\u{20ac}");
        assert_eq!(s(&decode(&u("%ED%A0%80x"))), "%ED%A0%80x");
    }

    #[test]
    fn parse_and_stringify() {
        let p = parse(&u(" ?a=1&b&a=2&&c=x+y "));
        assert_eq!(p.len(), 3);
        assert_eq!(p[0].1.len(), 2);
        assert_eq!(p[1].1, vec![None]);
        assert_eq!(s(p[2].1[0].as_ref().unwrap()), "x y");
        let out = stringify(&[
            (u("a b"), Value::Str(u("x!'()*\u{e9}"))),
            (u("n"), Value::Null),
            (u("l"), Value::List(vec![u("1"), u("2")])),
            (u("e"), Value::List(vec![])),
        ])
        .unwrap();
        assert_eq!(s(&out), "a%20b=x%21%27%28%29%2A%C3%A9&n&l=1&l=2");
        assert!(encode(&[0xD800]).is_none());
    }
}
