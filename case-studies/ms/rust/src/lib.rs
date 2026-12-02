//! Rust port of [`vercel/ms`](https://github.com/vercel/ms) (`src/index.ts` @ 4ff48ce).
//!
//! Behavior is identical to the original, including its quirks:
//! - `parse` returns `NaN` (not an error) for unrecognized input;
//! - the length limit counts UTF-16 code units, and allows 100 although the
//!   error message says "between 1 and 99";
//! - units are matched case-insensitively for ASCII letters only;
//! - formatting uses JavaScript's `Math.round` and `Number#toString` rules.

use std::fmt::{self, Write as _};

// Ported from: src/index.ts:1-7 (same evaluation order, so identical f64 values)
const S: f64 = 1000.0;
const M: f64 = S * 60.0;
const H: f64 = M * 60.0;
const D: f64 = H * 24.0;
const W: f64 = D * 7.0;
const Y: f64 = D * 365.25;
const MO: f64 = Y / 12.0;

/// Options for [`ms()`] and [`format()`]. Ported from: `interface Options`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Options {
    /// Use verbose formatting (`"2 hours"` instead of `"2h"`). Defaults to `false`.
    pub long: bool,
}

/// Input of [`ms()`]: the TypeScript overloads `ms(value: string)` and `ms(value: number)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value<'a> {
    /// Parse this string.
    Str(&'a str),
    /// Format this number of milliseconds.
    Num(f64),
}

/// Output of [`ms()`].
#[derive(Debug, Clone, PartialEq)]
pub enum Output {
    /// Result of parsing (may be `NaN`).
    Num(f64),
    /// Result of formatting.
    Str(String),
}

/// Errors thrown by the original. `Display` reproduces the original messages exactly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// `parse` input empty or longer than 100 UTF-16 code units. Holds the input.
    InvalidParseInput(String),
    /// `format` input not finite.
    InvalidFormatInput,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidParseInput(s) => write!(
                f,
                "Value provided to ms.parse() must be a string with length between 1 and 99. value={}",
                js_json_quote(s)
            ),
            Self::InvalidFormatInput => {
                f.write_str("Value provided to ms.format() must be of type number.")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Parse or format the given value. Ported from: `ms()`.
///
/// The original's third branch (value neither string nor number) cannot be
/// reached from typed Rust code and is therefore not represented.
///
/// # Errors
/// See [`parse()`] and [`format()`].
pub fn ms(value: Value<'_>, options: Option<Options>) -> Result<Output, Error> {
    match value {
        Value::Str(s) => parse(s).map(Output::Num),
        Value::Num(n) => format(n, options).map(Output::Str),
    }
}

/// Unit names accepted by the original regex, with their factor (`None` = milliseconds,
/// for which the original returns `n` itself).
const UNITS: [(&str, Option<f64>); 34] = [
    ("milliseconds", None),
    ("millisecond", None),
    ("msecs", None),
    ("msec", None),
    ("ms", None),
    ("seconds", Some(S)),
    ("second", Some(S)),
    ("secs", Some(S)),
    ("sec", Some(S)),
    ("s", Some(S)),
    ("minutes", Some(M)),
    ("minute", Some(M)),
    ("mins", Some(M)),
    ("min", Some(M)),
    ("m", Some(M)),
    ("hours", Some(H)),
    ("hour", Some(H)),
    ("hrs", Some(H)),
    ("hr", Some(H)),
    ("h", Some(H)),
    ("days", Some(D)),
    ("day", Some(D)),
    ("d", Some(D)),
    ("weeks", Some(W)),
    ("week", Some(W)),
    ("w", Some(W)),
    ("months", Some(MO)),
    ("month", Some(MO)),
    ("mo", Some(MO)),
    ("years", Some(Y)),
    ("year", Some(Y)),
    ("yrs", Some(Y)),
    ("yr", Some(Y)),
    ("y", Some(Y)),
];

/// Recognizer equivalent to the original regex
/// `/^(?<value>-?\d*\.?\d+) *(?<unit>milliseconds?|…|y)?$/i` (JS, no `u` flag).
///
/// Returns `(value, unit)` where `unit` is `None` when absent. Equivalence argument:
/// the value group can only be followed by `' '`, a unit letter, or the end, so it
/// is always the maximal run of `[0-9.]` after an optional `-`, and that run must
/// have the shape `D+` or `D*.D+`. `\d` is ASCII-only and `/i` folds ASCII only.
/// The faithful regex translation is kept in the tests (`reference_match`) and a
/// property test checks that both agree.
fn recognize(s: &str) -> Option<(&str, Option<&str>)> {
    let bytes = s.as_bytes();
    let start = usize::from(bytes.first() == Some(&b'-'));
    let run = bytes[start..]
        .iter()
        .take_while(|b| b.is_ascii_digit() || **b == b'.')
        .count();
    let value = &s[..start + run];
    let number = &value[start..];
    let valid = match number.find('.') {
        None => !number.is_empty(),
        Some(dot) => number.len() > dot + 1 && !number[dot + 1..].contains('.'),
    };
    if !valid {
        return None;
    }
    let rest = s[start + run..].trim_start_matches(' ');
    if rest.is_empty() {
        return Some((value, None));
    }
    UNITS
        .iter()
        .any(|(name, _)| rest.eq_ignore_ascii_case(name))
        .then_some((value, Some(rest)))
}

/// Parse a string into milliseconds. Ported from: `parse()`.
///
/// Returns `Ok(f64::NAN)` when the string is not recognized, like the original.
///
/// # Errors
/// [`Error::InvalidParseInput`] if `s` is empty or longer than 100 UTF-16 code units.
pub fn parse(s: &str) -> Result<f64, Error> {
    // UTF-16 length <= UTF-8 length, so counting is only needed for long inputs.
    let too_long = s.len() > 100 && s.encode_utf16().count() > 100;
    if s.is_empty() || too_long {
        return Err(Error::InvalidParseInput(s.to_owned()));
    }
    let Some((value, unit)) = recognize(s) else {
        return Ok(f64::NAN);
    };
    // parseFloat on a string of this shape always succeeds; Rust's parser accepts the
    // same syntax and is also correctly rounded.
    let n: f64 = value.parse().unwrap_or(f64::NAN);
    // unit defaults to "ms"; the original returns `n` itself for milliseconds.
    let factor = unit.and_then(|u| {
        UNITS
            .iter()
            .find(|(name, _)| u.eq_ignore_ascii_case(name))
            .and_then(|(_, f)| *f)
    });
    Ok(factor.map_or(n, |f| n * f))
}

/// Same as [`parse()`]. Ported from: `parseStrict()` (strictness is compile-time only in TS).
///
/// # Errors
/// See [`parse()`].
pub fn parse_strict(value: &str) -> Result<f64, Error> {
    parse(value)
}

/// Format milliseconds as a string. Ported from: `format()`.
///
/// # Errors
/// [`Error::InvalidFormatInput`] if `ms` is `NaN` or infinite.
pub fn format(ms: f64, options: Option<Options>) -> Result<String, Error> {
    if !ms.is_finite() {
        return Err(Error::InvalidFormatInput);
    }
    Ok(if options.is_some_and(|o| o.long) {
        fmt_long(ms)
    } else {
        fmt_short(ms)
    })
}

// Ported from: fmtShort()
fn fmt_short(ms: f64) -> String {
    let ms_abs = ms.abs();
    for (span, suffix) in [
        (Y, "y"),
        (MO, "mo"),
        (W, "w"),
        (D, "d"),
        (H, "h"),
        (M, "m"),
        (S, "s"),
    ] {
        if ms_abs >= span {
            return number_then(js_round(ms / span), &[suffix]);
        }
    }
    number_then(ms, &["ms"])
}

// Ported from: fmtLong()
fn fmt_long(ms: f64) -> String {
    let ms_abs = ms.abs();
    for (span, name) in [
        (Y, "year"),
        (MO, "month"),
        (W, "week"),
        (D, "day"),
        (H, "hour"),
        (M, "minute"),
        (S, "second"),
    ] {
        if ms_abs >= span {
            return plural(ms, ms_abs, span, name);
        }
    }
    number_then(ms, &[" ms"])
}

// Ported from: plural()
fn plural(ms: f64, ms_abs: f64, n: f64, name: &str) -> String {
    let is_plural = ms_abs >= n * 1.5;
    number_then(
        js_round(ms / n),
        &[" ", name, if is_plural { "s" } else { "" }],
    )
}

/// JavaScript `Math.round`: round half toward +∞, preserving `-0`.
#[must_use]
#[allow(
    clippy::float_cmp,
    reason = "exact comparison is the specified semantics"
)]
pub fn js_round(x: f64) -> f64 {
    if !x.is_finite() || x == x.trunc() {
        return x;
    }
    let floor = x.floor();
    let r = if x - floor >= 0.5 { floor + 1.0 } else { floor };
    if r == 0.0 && x.is_sign_negative() {
        -0.0
    } else {
        r
    }
}

/// `String(x)` followed by `parts`, built in one allocation (equivalent to a template literal).
fn number_then(x: f64, parts: &[&str]) -> String {
    let mut out = String::with_capacity(32);
    push_js_number(&mut out, x);
    for p in parts {
        out.push_str(p);
    }
    out
}

/// JavaScript `Number.prototype.toString()` (radix 10), per ECMAScript `Number::toString`.
#[must_use]
pub fn js_number_to_string(x: f64) -> String {
    let mut out = String::new();
    push_js_number(&mut out, x);
    out
}

/// Appends `String(x)` (JavaScript `Number#toString`) to `out`.
#[allow(clippy::float_cmp, reason = "exact integer test")]
pub fn push_js_number(out: &mut String, x: f64) {
    if x.is_nan() {
        return out.push_str("NaN");
    }
    if x == 0.0 {
        return out.push('0'); // also for -0
    }
    if x.is_infinite() {
        return out.push_str(if x > 0.0 { "Infinity" } else { "-Infinity" });
    }
    // Fast path: integers up to 2^53 print as their exact digits (shortest = exact here).
    if x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_992.0 {
        #[allow(
            clippy::cast_possible_truncation,
            reason = "integral and within i64 range"
        )]
        return push_i64(out, x as i64);
    }
    let sci = shortest_sci_half_even(x.abs());
    let (mantissa, exp) = sci.split_once('e').unwrap_or((sci.as_str(), "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let k = i64::try_from(digits.len()).unwrap_or(i64::MAX);
    let n = exp.parse::<i64>().unwrap_or(0) + 1; // decimal point position
    if x < 0.0 {
        out.push('-');
    }
    if k <= n && n <= 21 {
        out.push_str(&digits);
        out.extend(std::iter::repeat_n(
            '0',
            usize::try_from(n - k).unwrap_or(0),
        ));
    } else if 0 < n && n <= 21 {
        let split = usize::try_from(n).unwrap_or(0);
        out.push_str(&digits[..split]);
        out.push('.');
        out.push_str(&digits[split..]);
    } else if -6 < n && n <= 0 {
        out.push_str("0.");
        out.extend(std::iter::repeat_n('0', usize::try_from(-n).unwrap_or(0)));
        out.push_str(&digits);
    } else {
        out.push_str(&digits[..1]);
        if k > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('e');
        out.push(if n >= 1 { '+' } else { '-' });
        push_i64(out, (n - 1).abs());
    }
}

/// Appends the decimal digits of `v` without going through `core::fmt`.
fn push_i64(out: &mut String, v: i64) {
    if v < 0 {
        out.push('-');
    }
    let mut u = v.unsigned_abs();
    let mut buf = [0u8; 20];
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + u8::try_from(u % 10).unwrap_or(0);
        u /= 10;
        if u == 0 {
            break;
        }
    }
    out.extend(buf[i..].iter().map(|&b| char::from(b)));
}

/// Shortest round-tripping digits in scientific notation, breaking exact ties to even.
///
/// Rust's `{}`/`{:e}` produce the shortest digit count `k`, but when two `k`-digit
/// candidates are equally close to the exact binary value they may pick the odd one
/// (`-252687581194786.125` → `...786.13`). ECMAScript (and Python `repr`) require the
/// even one (`...786.12`). Rust's precision formatting rounds the exact value
/// half-to-even, so re-render with `k` significant digits and keep it if it round-trips.
#[allow(clippy::float_cmp, reason = "round-trip check must be exact")]
fn shortest_sci_half_even(x: f64) -> String {
    let shortest = format!("{x:e}");
    let k = shortest
        .split('e')
        .next()
        .map_or(1, |m| m.chars().filter(char::is_ascii_digit).count());
    let candidate = format!("{:.*e}", k.saturating_sub(1), x);
    if candidate.parse::<f64>().is_ok_and(|c| c == x) {
        candidate
    } else {
        shortest
    }
}

/// JavaScript `JSON.stringify(string)` (ES2019 well-formed variant).
#[must_use]
pub fn js_json_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c)); // writing to a String cannot fail
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::unreadable_literal)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Faithful translation of the original regex (the reference for `recognize`).
    /// `[0-9]`: JS `\d` is ASCII-only. `(?i-u)`: JS `/i` without `/u` folds ASCII only.
    fn reference_match(s: &str) -> Option<(String, Option<String>)> {
        let re = regex::Regex::new(
            r"(?i-u)^(?<value>-?[0-9]*\.?[0-9]+) *(?<unit>milliseconds?|msecs?|ms|seconds?|secs?|s|minutes?|mins?|m|hours?|hrs?|h|days?|d|weeks?|w|months?|mo|years?|yrs?|y)?$",
        )
        .expect("valid regex");
        re.captures(s).map(|c| {
            (
                c["value"].to_owned(),
                c.name("unit").map(|u| u.as_str().to_owned()),
            )
        })
    }

    fn own(r: Option<(&str, Option<&str>)>) -> Option<(String, Option<String>)> {
        r.map(|(v, u)| (v.to_owned(), u.map(str::to_owned)))
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(20_000))]
        #[test]
        fn recognizer_equals_regex(s in "[-0-9. a-zA-Z\u{17f}\u{212a}]{0,16}") {
            prop_assert_eq!(own(recognize(&s)), reference_match(&s));
        }

        #[test]
        fn recognizer_equals_regex_structured(
            sign in "-?", int in "[0-9]{0,4}", dot in "\\.?", frac in "[0-9]{0,3}",
            sp in " {0,3}", unit in "(ms|s|m|h|d|w|mo|y|years?|hrs?|mins?|secs?|msecs?|months?|weeks?|days?|hours?|minutes?|seconds?|milliseconds?|x|)",
            upper in any::<bool>(),
        ) {
            let unit = if upper { unit.to_ascii_uppercase() } else { unit };
            let s = format!("{sign}{int}{dot}{frac}{sp}{unit}");
            prop_assert_eq!(own(recognize(&s)), reference_match(&s));
        }
    }

    #[test]
    fn js_number_formatting() {
        for (x, s) in [
            (1.0, "1"),
            (-1.5, "-1.5"),
            (1e21, "1e+21"),
            (1e20, "100000000000000000000"),
            (1e-7, "1e-7"),
            (1e-6, "0.000001"),
            (123.456, "123.456"),
            (-0.0, "0"),
            (5e-324, "5e-324"),
            (1.7976931348623157e308, "1.7976931348623157e+308"),
            (-252_687_581_194_786.12, "-252687581194786.12"), // exact tie -> even digit
        ] {
            assert_eq!(js_number_to_string(x), s);
        }
    }

    #[test]
    fn js_math_round() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(0.499_999_999_999_999_94), 0.0);
        assert!(js_round(-0.4).is_sign_negative());
    }

    #[test]
    fn non_ascii_case_folding_is_not_applied() {
        assert!(parse("1\u{17f}").is_ok_and(f64::is_nan)); // "ſ" must not match "s"
        assert!(parse("1\u{212a}").is_ok_and(f64::is_nan)); // Kelvin sign
    }
}
