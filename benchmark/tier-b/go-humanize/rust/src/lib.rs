//! Rust port of the numeric core of [dustin/go-humanize] at `056ccdc`.
//!
//! Ported: `bytes.go`, `comma.go` (non-big), `ftoa.go`, `si.go`, `number.go`,
//! `ordinals.go`. Not ported (stay in Go behind the cgo boundary): the `big.*`
//! variants, `times.go`, `english/`. Every function keeps the Go behavior,
//! including the odd parts; see `MIGRATION_LOG.md`.
//!
//! [dustin/go-humanize]: https://github.com/dustin/go-humanize
#![forbid(unsafe_code)]

pub mod gomath;
pub mod gostrconv;

use gomath::{f64_to_i64, log, modf, pow, pow10};
pub use gostrconv::{NumErrKind, NumError};
use std::fmt;

/// Errors with the same `Error()` text as the Go originals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Num(NumError),
    /// `fmt.Errorf("too large: %v", s)`
    TooLarge(Vec<u8>),
    /// `fmt.Errorf("unhandled size name: %v", extra)`
    UnhandledSize(Vec<u8>),
    /// `errors.New("invalid input")`
    Invalid,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Num(e) => e.fmt(f),
            Error::TooLarge(s) => write!(f, "too large: {}", go_v(s)),
            Error::UnhandledSize(s) => write!(f, "unhandled size name: {}", go_v(s)),
            Error::Invalid => f.write_str("invalid input"),
        }
    }
}

impl std::error::Error for Error {}

/// `%v` of a Go string: raw bytes; shown lossily here (identical for valid UTF-8).
fn go_v(s: &[u8]) -> String {
    String::from_utf8_lossy(s).into_owned()
}

// ------------------------------------------------------------------ bytes.go

const SI_SIZES: [&str; 7] = ["B", "kB", "MB", "GB", "TB", "PB", "EB"];
const IEC_SIZES: [&str; 7] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];

fn logn(n: f64, b: f64) -> f64 {
    log(n) / log(b)
}

fn count_digits(mut n: i64) -> i64 {
    let mut digits = 0;
    while n != 0 {
        n /= 10;
        digits += 1;
    }
    digits
}

fn humanate_bytes(s: u64, base: f64, min_digits: i64, sizes: &[&str; 7]) -> String {
    if s < 10 {
        return format!("{s} B");
    }
    let mut e = logn(s as f64, base).floor();
    let mut val = s as f64 / pow(base, e);
    let int_digits = count_digits(f64_to_i64(val));
    let mut digits = (min_digits - int_digits).max(0);
    let rounding = pow10(digits);
    val = (val * rounding + 0.5).floor() / rounding;
    let new_int_digits = count_digits(f64_to_i64(val));
    if new_int_digits > int_digits {
        digits = (digits - (new_int_digits - int_digits)).max(0);
    }
    if val >= base && (e as i64) + 1 < sizes.len() as i64 {
        e += 1.0;
        val /= base;
        digits = (min_digits - count_digits(f64_to_i64(val))).max(0);
    }
    let suffix = sizes[e as usize];
    format!("{} {suffix}", go_fixed(val, digits))
}

/// `%.*f` with Go's spelling of the specials.
fn go_fixed(v: f64, digits: i64) -> String {
    if v.is_nan() {
        return "NaN".into();
    }
    if v.is_infinite() {
        return if v > 0.0 {
            "+Inf".into()
        } else {
            "-Inf".into()
        };
    }
    format!("{v:.p$}", p = digits as usize)
}

/// `Bytes(82854982) -> "83 MB"`
pub fn bytes(s: u64) -> String {
    humanate_bytes(s, 1000.0, 2, &SI_SIZES)
}

/// `BytesN(82854982, 3) -> "82.9 MB"`
pub fn bytes_n(s: u64, n: i64) -> String {
    humanate_bytes(s, 1000.0, n, &SI_SIZES)
}

/// `IBytes(82854982) -> "79 MiB"`
pub fn ibytes(s: u64) -> String {
    humanate_bytes(s, 1024.0, 2, &IEC_SIZES)
}

/// `IBytesN(82854982, 4) -> "79.02 MiB"`
pub fn ibytes_n(s: u64, n: i64) -> String {
    humanate_bytes(s, 1024.0, n, &IEC_SIZES)
}

fn bytes_size(name: &str) -> Option<u64> {
    const K: u64 = 1000;
    Some(match name {
        "b" | "" => 1,
        "kib" | "ki" => 1 << 10,
        "kb" | "k" => K,
        "mib" | "mi" => 1 << 20,
        "mb" | "m" => K.pow(2),
        "gib" | "gi" => 1 << 30,
        "gb" | "g" => K.pow(3),
        "tib" | "ti" => 1 << 40,
        "tb" | "t" => K.pow(4),
        "pib" | "pi" => 1 << 50,
        "pb" | "p" => K.pow(5),
        "eib" | "ei" => 1 << 60,
        "eb" | "e" => K.pow(6),
        _ => return None,
    })
}

/// Go's `unicode.IsDigit`: any Unicode `Nd` character. `char::is_numeric` is
/// wider (it includes `No`/`Nl`, e.g. '½', 'Ⅻ'), so use Nd via `to_digit`-style
/// checks: ASCII fast path, then the decimal-digit ranges (Unicode Nd blocks are
/// runs of ten starting at a code point ending in 0 or 6).
fn is_go_digit(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_digit();
    }
    ND_STARTS
        .iter()
        .any(|&start| (start..start + 10).contains(&(c as u32)))
}

/// First code point of every Unicode 15.0 `Nd` run (the version Go 1.24 uses).
const ND_STARTS: &[u32] = &[
    0x0660, 0x06F0, 0x07C0, 0x0966, 0x09E6, 0x0A66, 0x0AE6, 0x0B66, 0x0BE6, 0x0C66, 0x0CE6, 0x0D66,
    0x0DE6, 0x0E50, 0x0ED0, 0x0F20, 0x1040, 0x1090, 0x17E0, 0x1810, 0x1946, 0x19D0, 0x1A80, 0x1A90,
    0x1B50, 0x1BB0, 0x1C40, 0x1C50, 0xA620, 0xA8D0, 0xA900, 0xA9D0, 0xA9F0, 0xAA50, 0xABF0, 0xFF10,
    0x104A0, 0x10D30, 0x11066, 0x110F0, 0x11136, 0x111D0, 0x112F0, 0x11450, 0x114D0, 0x11650,
    0x116C0, 0x11730, 0x118E0, 0x11950, 0x11C50, 0x11D50, 0x11DA0, 0x11F50, 0x16A60, 0x16AC0,
    0x16B50, 0x1D7CE, 0x1D7D8, 0x1D7E2, 0x1D7EC, 0x1D7F6, 0x1E140, 0x1E2F0, 0x1E4F0, 0x1E950,
    0x1FBF0,
];

/// Decode like Go's `for _, r := range s`: an invalid byte is one U+FFFD of
/// width 1 (Rust's `from_utf8_lossy` groups up to 3 invalid bytes into one).
fn go_runes(s: &[u8]) -> Vec<(char, usize)> {
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let want = match s[i] {
            0x00..=0x7F => 1,
            0xC0..=0xDF => 2,
            0xE0..=0xEF => 3,
            0xF0..=0xF7 => 4,
            _ => 0,
        };
        let c = (want > 0 && i + want <= s.len())
            .then(|| std::str::from_utf8(&s[i..i + want]).ok())
            .flatten()
            .and_then(|t| t.chars().next());
        match c {
            Some(c) => {
                out.push((c, want));
                i += want;
            }
            None => {
                out.push(('\u{FFFD}', 1));
                i += 1;
            }
        }
    }
    out
}

/// Go's `strings.TrimSpace` then `strings.ToLower`, on possibly invalid UTF-8.
/// TrimSpace slices the original bytes; ToLower re-encodes every rune, so an
/// invalid byte comes out as U+FFFD. Lowercasing uses Go's simple per-rune
/// mapping: 'İ' becomes 'i' (Rust's full mapping gives "i\u{307}" and would
/// make "kİb" miss the "kib" table entry).
fn trim_lower(s: &[u8]) -> Vec<u8> {
    if s.is_ascii() {
        // Go's ASCII spaces include \v; Rust's `trim_ascii` does not trim \v.
        let sp = |b: &u8| matches!(b, b' ' | b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r');
        let start = s.iter().position(|b| !sp(b)).unwrap_or(s.len());
        let end = s.iter().rposition(|b| !sp(b)).map_or(start, |e| e + 1);
        return s[start..end].to_ascii_lowercase();
    }
    let runes = go_runes(s);
    let is_space = |c: char| c.is_whitespace();
    let start = runes.iter().take_while(|(c, _)| is_space(*c)).count();
    let end = runes.len()
        - runes[start..]
            .iter()
            .rev()
            .take_while(|(c, _)| is_space(*c))
            .count();
    let mut out = String::new();
    if runes[start..end]
        .iter()
        .all(|(c, w)| c.is_ascii() && *w == 1)
    {
        for (c, _) in &runes[start..end] {
            out.push(c.to_ascii_lowercase());
        }
    } else {
        for (c, _) in &runes[start..end] {
            match *c {
                '\u{130}' => out.push('i'),
                c => out.extend(c.to_lowercase()),
            }
        }
    }
    out.into_bytes()
}

/// `ParseBytes("42 MB") -> 42000000`
pub fn parse_bytes(s: &[u8]) -> Result<u64, Error> {
    // Go counts *runes* here but slices *bytes* with the count: a multi-byte
    // digit ('٣') makes the slice cut mid-character. Kept, since it decides
    // which error comes back.
    let mut last_digit = 0usize;
    let mut has_comma = false;
    for chunk in s.utf8_chunks() {
        let mut stop = false;
        for c in chunk.valid().chars() {
            if !(is_go_digit(c) || c == '.' || c == ',') {
                stop = true;
                break;
            }
            if c == ',' {
                has_comma = true;
            }
            last_digit += 1;
        }
        if stop || !chunk.invalid().is_empty() {
            break; // invalid byte decodes as U+FFFD, which is not a digit
        }
    }
    let last_digit = last_digit.min(s.len());
    let mut num = s[..last_digit].to_vec();
    if has_comma {
        num.retain(|&b| b != b',');
    }
    let f = gostrconv::parse_float(&num).map_err(|(_, e)| Error::Num(e))?;
    let extra = trim_lower(&s[last_digit..]);
    let m = std::str::from_utf8(&extra).ok().and_then(bytes_size);
    let Some(m) = m else {
        return Err(Error::UnhandledSize(extra));
    };
    if !num.contains(&b'.') {
        if let Some(v) = gostrconv::parse_uint(&num) {
            return match v.checked_mul(m) {
                Some(p) => Ok(p),
                None => Err(Error::TooLarge(s.to_vec())),
            };
        }
    }
    let f = f * m as f64;
    if f >= u64::MAX as f64 {
        return Err(Error::TooLarge(s.to_vec()));
    }
    Ok(f as u64)
}

// ------------------------------------------------------------------ comma.go

/// `Comma(834142) -> "834,142"`
pub fn comma(v: i64) -> String {
    if v & !0b111 == 0 {
        return ((v as u8 + b'0') as char).to_string();
    }
    if v == i64::MIN {
        return "-9,223,372,036,854,775,808".into();
    }
    let neg = v < 0;
    let digits = v.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    if neg {
        out.push('-');
    }
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `Commaf(834142.32) -> "834,142.32"`
pub fn commaf(v: f64) -> String {
    if v.is_nan() {
        return "NaN".into();
    }
    if v == f64::INFINITY {
        return "+Inf".into();
    }
    if v == f64::NEG_INFINITY {
        return "-Inf".into();
    }
    let mut buf = String::new();
    let mut v = v;
    if v < 0.0 {
        buf.push('-');
        v = -v;
    }
    let text = gostrconv::format_f(v, -1);
    let mut parts = text.splitn(2, '.');
    let int = parts.next().unwrap_or_default();
    let frac = parts.next();
    let mut pos = 0;
    if !int.len().is_multiple_of(3) {
        pos = int.len() % 3;
        buf.push_str(&int[..pos]);
        buf.push(',');
    }
    while pos < int.len() {
        buf.push_str(&int[pos..pos + 3]);
        buf.push(',');
        pos += 3;
    }
    buf.pop();
    if let Some(frac) = frac {
        buf.push('.');
        buf.push_str(frac);
    }
    buf
}

/// `CommafWithDigits(834142.32, 1) -> "834,142.3"`
pub fn commaf_with_digits(f: f64, decimals: i64) -> String {
    let mut s = strip_trailing_digits(&commaf(f), decimals);
    if decimals <= 0 {
        return s;
    }
    match s.find('.') {
        None => {
            s.push('.');
            s.push_str(&"0".repeat(decimals as usize));
        }
        Some(dot) => {
            let have = (s.len() - dot - 1) as i64;
            if have < decimals {
                s.push_str(&"0".repeat((decimals - have) as usize));
            }
        }
    }
    s
}

/// `ParseComma("1,234") -> 1234`
pub fn parse_comma(s: &[u8]) -> Result<i64, (i64, Error)> {
    let clean: Vec<u8> = s.iter().copied().filter(|&b| b != b',').collect();
    gostrconv::parse_int(&clean).map_err(|(v, e)| (v, Error::Num(e)))
}

/// `ParseCommaf("1,234.5") -> 1234.5`
pub fn parse_commaf(s: &[u8]) -> Result<f64, (f64, Error)> {
    let clean: Vec<u8> = s.iter().copied().filter(|&b| b != b',').collect();
    gostrconv::parse_float(&clean).map_err(|(v, e)| (v, Error::Num(e)))
}

// ------------------------------------------------------------------- ftoa.go

fn strip_trailing_zeros(s: &str) -> String {
    if !s.contains('.') {
        return s.to_string();
    }
    let b = s.as_bytes();
    let mut offset = b.len() - 1;
    while offset > 0 {
        if b[offset] == b'.' {
            offset -= 1;
            break;
        }
        if b[offset] != b'0' {
            break;
        }
        offset -= 1;
    }
    s[..=offset].to_string()
}

fn strip_trailing_digits(s: &str, digits: i64) -> String {
    if let Some(i) = s.find('.') {
        if digits <= 0 {
            return s[..i].to_string();
        }
        let i = i + 1;
        if digits >= (s.len() - i) as i64 {
            return s.to_string();
        }
        return s[..i + digits as usize].to_string();
    }
    s.to_string()
}

/// `Ftoa(2.24) -> "2.24"`
pub fn ftoa(num: f64) -> String {
    strip_trailing_zeros(&gostrconv::format_f(num, 6))
}

/// `FtoaWithDigits(2.245, 2) -> "2.24"`
pub fn ftoa_with_digits(num: f64, digits: i64) -> String {
    strip_trailing_zeros(&strip_trailing_digits(&gostrconv::format_f(num, 6), digits))
}

// --------------------------------------------------------------------- si.go

const SI_MIN_EXP: f64 = -30.0;
const SI_MAX_EXP: f64 = 30.0;

fn si_prefix(exp: f64) -> &'static str {
    match exp as i64 {
        -30 => "q",
        -27 => "r",
        -24 => "y",
        -21 => "z",
        -18 => "a",
        -15 => "f",
        -12 => "p",
        -9 => "n",
        -6 => "µ",
        -3 => "m",
        3 => "k",
        6 => "M",
        9 => "G",
        12 => "T",
        15 => "P",
        18 => "E",
        21 => "Z",
        24 => "Y",
        27 => "R",
        30 => "Q",
        _ => "",
    }
}

fn si_multiplier(prefix: &str) -> Option<f64> {
    let exp = match prefix {
        "q" => -30,
        "r" => -27,
        "y" => -24,
        "z" => -21,
        "a" => -18,
        "f" => -15,
        "p" => -12,
        "n" => -9,
        "µ" => -6,
        "m" => -3,
        "" => 0,
        "k" => 3,
        "M" => 6,
        "G" => 9,
        "T" => 12,
        "P" => 15,
        "E" => 18,
        "Z" => 21,
        "Y" => 24,
        "R" => 27,
        "Q" => 30,
        "μ" => return Some(1e-6), // GREEK SMALL LETTER MU alias: the literal, not Pow
        _ => return None,
    };
    Some(pow(10.0, f64::from(exp)))
}

/// `ComputeSI(2.2345e-12) -> (2.2345, "p")`
pub fn compute_si(input: f64) -> (f64, &'static str) {
    if input == 0.0 {
        return (0.0, "");
    }
    if input.is_infinite() || input.is_nan() {
        return (input, "");
    }
    let mag = input.abs();
    let mut exponent = logn(mag, 10.0).floor();
    exponent = (exponent / 3.0).floor() * 3.0;
    exponent = exponent.clamp(SI_MIN_EXP, SI_MAX_EXP);
    let mut value = mag / pow(10.0, exponent);
    if value == 1000.0 && exponent + 3.0 <= SI_MAX_EXP {
        exponent += 3.0;
        value = mag / pow(10.0, exponent);
    }
    (value.copysign(input), si_prefix(exponent))
}

/// `SI(1000000, "B") -> "1 MB"`. Units are bytes: Go strings need not be UTF-8.
pub fn si(input: f64, unit: &[u8]) -> Vec<u8> {
    let (value, prefix) = compute_si(input);
    [format!("{} {prefix}", ftoa(value)).as_bytes(), unit].concat()
}

/// `SIWithDigits(2.2345e-12, 2, "F") -> "2.23 pF"`
pub fn si_with_digits(input: f64, decimals: i64, unit: &[u8]) -> Vec<u8> {
    let (value, prefix) = compute_si(input);
    [
        format!("{} {prefix}", ftoa_with_digits(value, decimals)).as_bytes(),
        unit,
    ]
    .concat()
}

/// `ParseSI`'s failure: Go still returns `base * mag` and the unit with the error.
pub type ParseSiError = (f64, Vec<u8>, Error);

/// `ParseSI("2.2345 pF") -> (2.2345e-12, "F")`.
///
/// Go matches `^([\-0-9.]+)\s?([prefixes]?)(.*)` with RE2: `\s` is ASCII only
/// and `.` stops at `\n`, so the unit is cut at the first newline. On a
/// `ParseFloat` error Go still returns `base * mag`; so does this (in `Err`).
pub fn parse_si(input: &[u8]) -> Result<(f64, Vec<u8>), ParseSiError> {
    let num_end = input
        .iter()
        .take_while(|&&b| b == b'-' || b == b'.' || b.is_ascii_digit())
        .count();
    if num_end == 0 {
        return Err((0.0, Vec::new(), Error::Invalid));
    }
    let mut i = num_end;
    if i < input.len() && matches!(input[i], b'\t' | b'\n' | b'\x0c' | b'\r' | b' ') {
        i += 1;
    }
    let mut prefix = "";
    if let Some(&(c, w)) = go_runes(&input[i..input.len().min(i + 4)]).first() {
        if w == c.len_utf8() && "qryzafpnµmkMGTPEZYRQμ".contains(c) {
            prefix = std::str::from_utf8(&input[i..i + w]).unwrap_or("");
            i += w;
        }
    }
    let unit_end = input[i..]
        .iter()
        .position(|&b| b == b'\n')
        .map_or(input.len(), |p| i + p);
    let unit = input[i..unit_end].to_vec();
    let mag = si_multiplier(prefix).unwrap_or(0.0);
    match gostrconv::parse_float(&input[..num_end]) {
        Ok(base) => Ok((base * mag, unit)),
        Err((base, e)) => Err((base * mag, unit, Error::Num(e))),
    }
}

// ----------------------------------------------------------------- number.go

const PRECISION_MULTIPLIERS: [f64; 10] = [1.0, 10.0, 100.0, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9];
const PRECISION_ROUNDERS: [f64; 10] = [
    0.5,
    0.05,
    0.005,
    0.0005,
    0.00005,
    0.000005,
    0.0000005,
    0.00000005,
    0.000000005,
    0.0000000005,
];

/// A Go panic value, as `fmt.Sprint(recover())` prints it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panic(pub String);

/// `FormatFloat("#,###.##", 12345.6789) -> "12,345.68"`. Go panics on a bad
/// format string; that becomes `Err(Panic)` with the same message.
pub fn format_float(format: &[u8], n: f64) -> Result<String, Panic> {
    if n.is_nan() {
        return Ok("NaN".into());
    }
    if n > f64::MAX {
        return Ok("Infinity".into());
    }
    if n < -f64::MAX {
        return Ok("-Infinity".into());
    }
    let mut precision: usize = 2;
    let mut decimal_str = ".".to_string();
    let mut thousand_str = ",".to_string();
    let mut positive_str = "";
    let negative_str = "-";

    if !format.is_empty() {
        let format: Vec<char> = go_runes(format).into_iter().map(|(c, _)| c).collect();
        precision = 9;
        thousand_str = String::new();
        let mut idx: Vec<usize> = (0..format.len())
            .filter(|&i| format[i] != '#' && format[i] != '0')
            .collect();
        if !idx.is_empty() {
            if idx[0] == 0 {
                if format[idx[0]] != '+' {
                    return Err(Panic(
                        "FormatFloat(): invalid positive sign directive".into(),
                    ));
                }
                positive_str = "+";
                idx.remove(0);
            }
            if idx.len() == 2 {
                if idx[1] - idx[0] != 4 {
                    return Err(Panic(
                        "FormatFloat(): thousands separator directive must be followed by 3 digit-specifiers".into(),
                    ));
                }
                thousand_str = format[idx[0]].to_string();
                idx.remove(0);
            }
            if idx.len() == 1 {
                decimal_str = format[idx[0]].to_string();
                precision = format.len() - idx[0] - 1;
            }
        }
    }
    let mut n = n;
    let sign_str = if n >= 0.000000001 {
        positive_str
    } else if n <= -0.000000001 {
        n = -n;
        negative_str
    } else {
        n = 0.0;
        ""
    };
    let Some(&rounder) = PRECISION_ROUNDERS.get(precision) else {
        return Err(Panic(format!(
            "runtime error: index out of range [{precision}] with length 10"
        )));
    };
    let (intf, fracf) = modf(n + rounder);
    let mut int_str = gostrconv::format_f(intf, 0);
    if !thousand_str.is_empty() {
        let mut i = int_str.len();
        while i > 3 {
            i -= 3;
            int_str.insert_str(i, &thousand_str);
        }
    }
    if precision == 0 {
        return Ok(format!("{sign_str}{int_str}"));
    }
    let mut frac_str = f64_to_i64(fracf * PRECISION_MULTIPLIERS[precision]).to_string();
    if frac_str.len() < precision {
        frac_str = format!(
            "{}{frac_str}",
            &"000000000000000"[..precision - frac_str.len()]
        );
    }
    Ok(format!("{sign_str}{int_str}{decimal_str}{frac_str}"))
}

/// `FormatInteger(format, n)` is `FormatFloat(format, float64(n))`.
pub fn format_integer(format: &[u8], n: i64) -> Result<String, Panic> {
    format_float(format, n as f64)
}

// --------------------------------------------------------------- ordinals.go

/// `Ordinal(3) -> "3rd"` (Go `%` truncates, so -1 is "-1th", as in Go).
pub fn ordinal(x: i64) -> String {
    let suffix = match x % 10 {
        1 if x % 100 != 11 => "st",
        2 if x % 100 != 12 => "nd",
        3 if x % 100 != 13 => "rd",
        _ => "th",
    };
    format!("{x}{suffix}")
}

#[cfg(test)]
mod tests;
