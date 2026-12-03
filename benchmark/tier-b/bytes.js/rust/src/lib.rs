//! Port of [bytes.js](https://github.com/visionmedia/bytes.js): `format()` and
//! `parse()` of byte sizes.
//!
//! The JavaScript is short but leans on engine semantics, all reproduced here:
//! `Number.prototype.toFixed` (exact decimal rounding, exponent form at 1e21),
//! two regular expressions applied to its output, a unit table that is a plain
//! object (so `"constructor"` is a unit), `parseInt`/`parseFloat`, and a
//! case-insensitive regex that, without the `u` flag, folds ASCII only.
//! Strings are UTF-16 code units, as in JavaScript.

use num_bigint::BigUint;

const KB: f64 = 1024.0;
const MB: f64 = 1_048_576.0;
const GB: f64 = 1_073_741_824.0;
const TB: f64 = 1_099_511_627_776.0;
const PB: f64 = 1_125_899_906_842_624.0;

/// `map[unit.toLowerCase()]` on the plain-object unit table.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Lookup {
    Missing,
    Factor(f64),
    /// An `Object.prototype` member (`constructor`, `__proto__`): truthy, and
    /// dividing by it gives NaN.
    Inherited,
}

fn lookup(unit: &[u16]) -> Lookup {
    // JS toLowerCase; only results that spell a key matter, and per-character
    // lowering decides those (the Kelvin sign U+212A lowers to `k`).
    let mut lower = String::new();
    for c in char::decode_utf16(unit.iter().copied()) {
        match c {
            Ok(c) => lower.extend(c.to_lowercase()),
            Err(_) => return Lookup::Missing,
        }
    }
    match lower.as_str() {
        "b" => Lookup::Factor(1.0),
        "kb" => Lookup::Factor(KB),
        "mb" => Lookup::Factor(MB),
        "gb" => Lookup::Factor(GB),
        "tb" => Lookup::Factor(TB),
        "pb" => Lookup::Factor(PB),
        "constructor" | "__proto__" => Lookup::Inherited,
        _ => Lookup::Missing,
    }
}

/// `toFixed`'s RangeError.
#[derive(Debug, PartialEq)]
pub struct RangeError;

pub const TO_FIXED_RANGE: &str = "toFixed() digits argument must be between 0 and 100";

/// JavaScript `Number::toString(x)` for |x| >= 1e21 (always exponent form
/// there), NaN and the infinities.
fn js_number_to_string_large(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    // Rust's `{:e}` is the shortest round-trip form, the digits JS picks.
    let s = format!("{x:e}");
    match s.split_once('e') {
        Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
        _ => s,
    }
}

/// `Number.prototype.toFixed(digits)` with `digits` a JS number.
pub fn to_fixed(x: f64, digits: f64) -> Result<String, RangeError> {
    // ToIntegerOrInfinity
    let f = if digits.is_nan() { 0.0 } else { digits.trunc() };
    if !f.is_finite() || !(0.0..=100.0).contains(&f) {
        return Err(RangeError);
    }
    let f = f as usize;
    if !x.is_finite() || x.abs() >= 1e21 {
        return Ok(js_number_to_string_large(x));
    }
    let (sign, x) = if x < 0.0 { ("-", -x) } else { ("", x) };
    // n = the integer closest to x * 10^f, ties to the larger: exact, on the
    // binary value of x.
    let bits = x.to_bits();
    let exp = ((bits >> 52) & 0x7ff) as i64;
    let frac = bits & ((1 << 52) - 1);
    let (mant, e2) = if exp == 0 {
        (frac, -1074)
    } else {
        (frac | (1 << 52), exp - 1075)
    };
    let n = if f <= 17 {
        // Fits in u128: mant < 2^53, 10^17 < 2^57, and x < 1e21 < 2^70.
        let scaled = u128::from(mant) * 10u128.pow(f as u32);
        if e2 >= 0 {
            (scaled << e2).to_string()
        } else if -e2 > 120 {
            // x * 10^f < 2^-11: rounds to 0.
            "0".to_string()
        } else {
            let sh = (-e2) as u32;
            (((scaled << 1) + (1u128 << sh)) >> (sh + 1)).to_string()
        }
    } else {
        to_fixed_digits_big(mant, e2, f)
    };
    let mut m = n;
    if f == 0 {
        return Ok(format!("{sign}{m}"));
    }
    if m.len() <= f {
        m = format!("{}{m}", "0".repeat(f + 1 - m.len()));
    }
    let (a, b) = m.split_at(m.len() - f);
    Ok(format!("{sign}{a}.{b}"))
}

/// The integer closest to `mant * 2^e2 * 10^f` (ties up), in decimal, for any `f`.
fn to_fixed_digits_big(mant: u64, e2: i64, f: usize) -> String {
    let scaled = BigUint::from(mant) * BigUint::from(10u32).pow(f as u32);
    let n = if e2 >= 0 {
        scaled << (e2 as usize)
    } else {
        let sh = (-e2) as usize;
        ((scaled << 1usize) + (BigUint::from(1u32) << sh)) >> (sh + 1)
    };
    n.to_str_radix(10)
}

/// `str.replace(/(?:\.0*|(\.[^0]+)0+)$/, '$1')`: the first position where
/// either alternative matches wins; only that match is replaced.
fn strip_decimals(s: &mut Vec<u16>) {
    const DOT: u16 = b'.' as u16;
    const ZERO: u16 = b'0' as u16;
    for i in 0..s.len() {
        if s[i] != DOT {
            continue;
        }
        let tail = &s[i + 1..];
        if tail.iter().all(|&c| c == ZERO) {
            s.truncate(i);
            return;
        }
        let x = tail.iter().take_while(|&&c| c != ZERO).count();
        if x > 0 && x < tail.len() && tail[x..].iter().all(|&c| c == ZERO) {
            s.truncate(i + 1 + x);
            return;
        }
    }
}

fn is_word(c: u16) -> bool {
    c < 128 && (c as u8).is_ascii_alphanumeric() || c == u16::from(b'_')
}

fn is_digit(c: u16) -> bool {
    (u16::from(b'0')..=u16::from(b'9')).contains(&c)
}

/// `s.replace(/\B(?=(\d{3})+(?!\d))/g, sep)` on the integer part.
fn group_thousands(s: &[u16], sep: &[u16]) -> Vec<u16> {
    let mut out = Vec::with_capacity(s.len() + s.len() / 3 * sep.len());
    for p in 0..=s.len() {
        let before = p > 0 && is_word(s[p - 1]);
        let after = p < s.len() && is_word(s[p]);
        let run = s[p..].iter().take_while(|&&c| is_digit(c)).count();
        if before == after && run > 0 && run % 3 == 0 {
            out.extend_from_slice(sep);
        }
        if p < s.len() {
            out.push(s[p]);
        }
    }
    out
}

/// `format()`'s options after the shim has checked their types. Empty strings
/// stand for the falsy defaults.
#[derive(Default)]
pub struct FormatOptions<'a> {
    pub thousands_separator: &'a [u16],
    pub unit_separator: &'a [u16],
    /// `None` is `undefined` (2 places).
    pub decimal_places: Option<f64>,
    pub fixed_decimals: bool,
    pub unit: &'a [u16],
}

fn utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// `bytes.format(value, options)`: `None` is `null`.
pub fn format(value: f64, o: &FormatOptions<'_>) -> Result<Option<Vec<u16>>, RangeError> {
    if !value.is_finite() {
        return Ok(None);
    }
    let mag = value.abs();
    let found = if o.unit.is_empty() {
        Lookup::Missing
    } else {
        lookup(o.unit)
    };
    let (factor, unit): (f64, Vec<u16>) = match found {
        Lookup::Factor(f) => (f, o.unit.to_vec()),
        Lookup::Inherited => (f64::NAN, o.unit.to_vec()),
        Lookup::Missing => {
            let (f, u) = if mag >= PB {
                (PB, "PB")
            } else if mag >= TB {
                (TB, "TB")
            } else if mag >= GB {
                (GB, "GB")
            } else if mag >= MB {
                (MB, "MB")
            } else if mag >= KB {
                (KB, "KB")
            } else {
                (1.0, "B")
            };
            (f, utf16(u))
        }
    };
    let val = value / factor;
    let mut s = utf16(&to_fixed(val, o.decimal_places.unwrap_or(2.0))?);
    if !o.fixed_decimals {
        strip_decimals(&mut s);
    }
    if !o.thousands_separator.is_empty() {
        let dot = s
            .iter()
            .position(|&c| c == u16::from(b'.'))
            .unwrap_or(s.len());
        let mut grouped = group_thousands(&s[..dot], o.thousands_separator);
        grouped.extend_from_slice(&s[dot..]);
        s = grouped;
    }
    s.extend_from_slice(o.unit_separator);
    s.extend_from_slice(&unit);
    Ok(Some(s))
}

/// ECMAScript StrWhiteSpaceChar (WhiteSpace and LineTerminator).
fn is_js_space(c: u16) -> bool {
    matches!(c, 0x09..=0x0d | 0x20 | 0xa0 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029
        | 0x202f | 0x205f | 0x3000 | 0xfeff)
}

fn ascii(s: &[u16]) -> Option<String> {
    s.iter()
        .map(|&c| if c < 128 { Some(c as u8 as char) } else { None })
        .collect()
}

/// `/^((-|\+)?(\d+(?:\.\d+)?)) *(kb|mb|gb|tb|pb)$/i` → (number text, factor).
/// Without the `u` flag, `i` never maps a non-ASCII character to ASCII.
fn match_with_unit(s: &[u16]) -> Option<(String, f64)> {
    let s = ascii(s)?;
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        i += 1;
    }
    let d0 = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == d0 {
        return None;
    }
    if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    let num = s[..i].to_owned();
    while i < b.len() && b[i] == b' ' {
        i += 1;
    }
    let factor = match s[i..].to_ascii_lowercase().as_str() {
        "kb" => KB,
        "mb" => MB,
        "gb" => GB,
        "tb" => TB,
        "pb" => PB,
        _ => return None,
    };
    Some((num, factor))
}

/// `parseInt(s, 10)`; NaN when no digits.
pub fn parse_int10(s: &[u16]) -> f64 {
    let mut i = s.iter().take_while(|&&c| is_js_space(c)).count();
    let mut neg = false;
    if i < s.len() && (s[i] == u16::from(b'-') || s[i] == u16::from(b'+')) {
        neg = s[i] == u16::from(b'-');
        i += 1;
    }
    let digits: String = s[i..]
        .iter()
        .take_while(|&&c| is_digit(c))
        .map(|&c| c as u8 as char)
        .collect();
    if digits.is_empty() {
        return f64::NAN;
    }
    let v: f64 = digits.parse().unwrap_or(f64::NAN);
    if neg {
        -v
    } else {
        v
    }
}

/// `bytes.parse(string)`: `None` is `null`.
pub fn parse(s: &[u16]) -> Option<f64> {
    let (value, factor) = match match_with_unit(s) {
        // parseFloat of a matched `[+-]?\d+(\.\d+)?` is a plain decimal parse.
        Some((num, factor)) => (num.parse::<f64>().unwrap_or(f64::NAN), factor),
        None => (parse_int10(s), 1.0),
    };
    if value.is_nan() {
        return None;
    }
    Some((factor * value).floor())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fmt(v: f64, o: &FormatOptions<'_>) -> String {
        String::from_utf16_lossy(&format(v, o).unwrap().unwrap())
    }

    #[test]
    fn to_fixed_matches_js() {
        assert_eq!(to_fixed(1.005, 2.0).unwrap(), "1.00"); // binary 1.00499...
        assert_eq!(to_fixed(1.5, 0.0).unwrap(), "2");
        assert_eq!(to_fixed(2.5, 0.0).unwrap(), "3");
        assert_eq!(to_fixed(-0.001, 2.0).unwrap(), "-0.00");
        assert_eq!(to_fixed(-0.0, 2.0).unwrap(), "0.00");
        assert_eq!(to_fixed(1.2e30, 2.0).unwrap(), "1.2e+30");
        assert_eq!(to_fixed(1.0, 101.0), Err(RangeError));
        assert_eq!(to_fixed(0.1, 20.0).unwrap(), "0.10000000000000000555");
        assert_eq!(to_fixed(123.456, 17.0).unwrap(), "123.45600000000000307");
    }

    #[test]
    fn fast_path_matches_bigint() {
        let mut x = 1.0e-30_f64;
        while x < 1e21 {
            for f in 0..=17 {
                let fast = to_fixed(x, f as f64).unwrap();
                let bits = x.to_bits();
                let exp = ((bits >> 52) & 0x7ff) as i64;
                let frac = bits & ((1 << 52) - 1);
                let (mant, e2) = if exp == 0 {
                    (frac, -1074)
                } else {
                    (frac | (1 << 52), exp - 1075)
                };
                let mut m = to_fixed_digits_big(mant, e2, f);
                if f > 0 {
                    if m.len() <= f {
                        m = format!("{}{m}", "0".repeat(f + 1 - m.len()));
                    }
                    m.insert(m.len() - f, '.');
                }
                assert_eq!(fast, m, "{x} {f}");
            }
            x *= 1.37;
        }
    }

    #[test]
    fn quirks() {
        let b: Vec<u16> = utf16("b");
        assert_eq!(
            fmt(
                1.2e30,
                &FormatOptions {
                    unit: &b,
                    ..Default::default()
                }
            ),
            "1.2e+3b"
        );
        assert_eq!(
            fmt(
                1.05 * 1024.0,
                &FormatOptions {
                    decimal_places: Some(3.0),
                    ..Default::default()
                }
            ),
            "1.050KB"
        );
        let c = utf16("constructor");
        assert_eq!(
            fmt(
                5.0,
                &FormatOptions {
                    unit: &c,
                    ..Default::default()
                }
            ),
            "NaNconstructor"
        );
        assert_eq!(parse(&utf16("1\u{212a}b")), Some(1.0));
        assert_eq!(parse(&utf16("1.5 KB")), Some(1536.0));
        assert_eq!(fmt(-0.001, &FormatOptions::default()), "-0B");
    }
}
