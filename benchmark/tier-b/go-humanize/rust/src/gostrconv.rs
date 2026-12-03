//! The parts of Go's `strconv` that go-humanize exposes through its results and
//! error messages: `ParseFloat`/`ParseInt`/`ParseUint` grammar, `Quote`, and
//! `FormatFloat(f, 'f', prec, 64)`.
//!
//! Rust's `str::parse::<f64>` accepts a different language (no `_`, no hex
//! floats, different special names), so Go's grammar is validated here first and
//! only a plain decimal string is handed to Rust's (also correctly rounded) parser.

use std::fmt;

/// `strconv.ErrSyntax` / `strconv.ErrRange`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumErrKind {
    Syntax,
    Range,
}

/// `*strconv.NumError`: `Func`, `Num` (raw bytes, may be invalid UTF-8), `Err`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumError {
    pub func: &'static str,
    pub num: Vec<u8>,
    pub kind: NumErrKind,
}

impl fmt::Display for NumError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let why = match self.kind {
            NumErrKind::Syntax => "invalid syntax",
            NumErrKind::Range => "value out of range",
        };
        write!(
            f,
            "strconv.{}: parsing {}: {}",
            self.func,
            quote(&self.num),
            why
        )
    }
}

fn lower(c: u8) -> u8 {
    c | 0x20
}

fn common_prefix_len_ignore_case(s: &[u8], prefix: &[u8]) -> usize {
    let n = prefix.len().min(s.len());
    (0..n).take_while(|&i| lower(s[i]) == prefix[i]).count()
}

/// `special()`: inf / infinity / nan, returning (value, bytes consumed).
fn special(s: &[u8]) -> Option<(f64, usize)> {
    let first = *s.first()?;
    let (sign, nsign, rest) = match first {
        b'+' => (1.0, 1, &s[1..]),
        b'-' => (-1.0, 1, &s[1..]),
        b'i' | b'I' => (1.0, 0, s),
        b'n' | b'N' => {
            // Go's math.NaN() is 0x7FF8000000000001, not Rust's 0x7FF8000000000000.
            return (common_prefix_len_ignore_case(s, b"nan") == 3).then_some((go_nan(), 3));
        }
        _ => return None,
    };
    let mut n = common_prefix_len_ignore_case(rest, b"infinity");
    if 3 < n && n < 8 {
        n = 3;
    }
    (n == 3 || n == 8).then_some((sign * f64::INFINITY, nsign + n))
}

fn underscore_ok(s: &[u8]) -> bool {
    let mut saw = b'^';
    let mut s = s;
    if !s.is_empty() && (s[0] == b'-' || s[0] == b'+') {
        s = &s[1..];
    }
    let mut i = 0;
    let mut hex = false;
    if s.len() >= 2 && s[0] == b'0' && matches!(lower(s[1]), b'b' | b'o' | b'x') {
        i = 2;
        saw = b'0';
        hex = lower(s[1]) == b'x';
    }
    while i < s.len() {
        let c = s[i];
        if c.is_ascii_digit() || hex && (b'a'..=b'f').contains(&lower(c)) {
            saw = b'0';
        } else if c == b'_' {
            if saw != b'0' {
                return false;
            }
            saw = b'_';
        } else {
            if saw == b'_' {
                return false;
            }
            saw = b'!';
        }
        i += 1;
    }
    saw != b'_'
}

struct Scanned {
    mantissa: u64,
    exp: i64,
    neg: bool,
    trunc: bool,
    hex: bool,
    end: usize,
    /// Significant decimal digits and Go's decimal-point position (value =
    /// 0.DIGITS × 10^dp), with Go's exponent cap of 10000 already applied.
    digits: Vec<u8>,
    dp: i64,
}

/// `readFloat`, ported line by line (returns None where Go returns ok=false).
fn read_float(s: &[u8]) -> Option<Scanned> {
    let mut i = 0;
    let mut underscores = false;
    let mut neg = false;
    if i >= s.len() {
        return None;
    }
    if s[i] == b'+' {
        i += 1;
    } else if s[i] == b'-' {
        neg = true;
        i += 1;
    }
    let mut base: u64 = 10;
    let mut max_mant_digits = 19;
    let mut exp_char = b'e';
    let mut hex = false;
    if i + 2 < s.len() && s[i] == b'0' && lower(s[i + 1]) == b'x' {
        base = 16;
        max_mant_digits = 16;
        i += 2;
        exp_char = b'p';
        hex = true;
    }
    let (mut sawdot, mut sawdigits) = (false, false);
    let (mut nd, mut nd_mant, mut dp): (i64, i64, i64) = (0, 0, 0);
    let mut mantissa: u64 = 0;
    let mut trunc = false;
    let mut digits = Vec::new();
    while i < s.len() {
        let c = s[i];
        if c == b'_' {
            underscores = true;
        } else if c == b'.' {
            if sawdot {
                break;
            }
            sawdot = true;
            dp = nd;
        } else if c.is_ascii_digit() {
            sawdigits = true;
            if c == b'0' && nd == 0 {
                dp -= 1;
                i += 1;
                continue;
            }
            nd += 1;
            digits.push(c);
            if nd_mant < max_mant_digits {
                mantissa = mantissa * base + u64::from(c - b'0');
                nd_mant += 1;
            } else if c != b'0' {
                trunc = true;
            }
        } else if base == 16 && (b'a'..=b'f').contains(&lower(c)) {
            sawdigits = true;
            nd += 1;
            if nd_mant < max_mant_digits {
                mantissa = mantissa * 16 + u64::from(lower(c) - b'a' + 10);
                nd_mant += 1;
            } else {
                trunc = true;
            }
        } else {
            break;
        }
        i += 1;
    }
    if !sawdigits {
        return None;
    }
    if !sawdot {
        dp = nd;
    }
    let dp10 = dp;
    if base == 16 {
        dp *= 4;
        nd_mant *= 4;
    }
    let mut exp10 = 0;
    if i < s.len() && lower(s[i]) == exp_char {
        i += 1;
        if i >= s.len() {
            return None;
        }
        let mut esign = 1;
        if s[i] == b'+' {
            i += 1;
        } else if s[i] == b'-' {
            i += 1;
            esign = -1;
        }
        if i >= s.len() || !s[i].is_ascii_digit() {
            return None;
        }
        let mut e: i64 = 0;
        while i < s.len() && (s[i].is_ascii_digit() || s[i] == b'_') {
            if s[i] == b'_' {
                underscores = true;
            } else if e < 10000 {
                e = e * 10 + i64::from(s[i] - b'0');
            }
            i += 1;
        }
        dp += e * esign;
        exp10 = e * esign;
    } else if base == 16 {
        return None;
    }
    let exp = if mantissa != 0 { dp - nd_mant } else { 0 };
    if underscores && !underscore_ok(&s[..i]) {
        return None;
    }
    Some(Scanned {
        mantissa,
        exp,
        neg,
        trunc,
        hex,
        end: i,
        digits,
        dp: dp10 + exp10,
    })
}

/// `atofHex`: round a hex mantissa to 53 bits, half to even, trunc as sticky bit.
fn atof_hex(mut mantissa: u64, mut exp: i64, neg: bool, trunc: bool) -> (f64, bool) {
    const MANTBITS: i64 = 52;
    const BIAS: i64 = -1023;
    let maxexp = (1i64 << 11) + BIAS - 2;
    let minexp = BIAS + 1;
    exp += MANTBITS;
    while mantissa != 0 && mantissa >> (MANTBITS + 2) == 0 {
        mantissa <<= 1;
        exp -= 1;
    }
    if trunc {
        mantissa |= 1;
    }
    while mantissa >> (1 + MANTBITS + 2) != 0 {
        mantissa = (mantissa >> 1) | (mantissa & 1);
        exp += 1;
    }
    while mantissa > 1 && exp < minexp - 2 {
        mantissa = (mantissa >> 1) | (mantissa & 1);
        exp += 1;
    }
    let mut round = mantissa & 3;
    mantissa >>= 2;
    round |= mantissa & 1;
    exp += 2;
    if round == 3 {
        mantissa += 1;
        if mantissa == 1 << (1 + MANTBITS) {
            mantissa >>= 1;
            exp += 1;
        }
    }
    if mantissa >> MANTBITS == 0 {
        exp = BIAS;
    }
    let mut range_err = false;
    if exp > maxexp {
        mantissa = 1 << MANTBITS;
        exp = maxexp + 1;
        range_err = true;
    }
    let mut bits = mantissa & ((1u64 << MANTBITS) - 1);
    bits |= (((exp - BIAS) as u64) & 0x7FF) << MANTBITS;
    if neg {
        bits |= 1 << 63;
    }
    (f64::from_bits(bits), range_err)
}

/// `strconv.ParseFloat(s, 64)`. On a range error Go returns ±Inf *and* the
/// error; callers that ignore the error still see the value, so both are kept.
pub fn parse_float(s: &[u8]) -> Result<f64, (f64, NumError)> {
    let err = |v: f64, kind| {
        (
            v,
            NumError {
                func: "ParseFloat",
                num: s.to_vec(),
                kind,
            },
        )
    };
    if let Some((v, n)) = special(s) {
        return if n == s.len() {
            Ok(v)
        } else {
            Err(err(0.0, NumErrKind::Syntax))
        };
    }
    // Fast path: plain decimals Rust parses identically. Go's exponent cap only
    // changes results when hundreds of digits offset it, so short inputs are safe.
    if s.len() < 300
        && !s.contains(&b'_')
        && !s.windows(2).any(|w| w[0] == b'0' && lower(w[1]) == b'x')
    {
        if let Some(v) = std::str::from_utf8(s)
            .ok()
            .filter(|t| is_plain_decimal(t.as_bytes()))
            .and_then(|t| t.parse::<f64>().ok())
        {
            return if v.is_infinite() {
                Err(err(v, NumErrKind::Range))
            } else {
                Ok(v)
            };
        }
    }
    let Some(sc) = read_float(s) else {
        return Err(err(0.0, NumErrKind::Syntax));
    };
    if sc.end != s.len() {
        return Err(err(0.0, NumErrKind::Syntax));
    }
    if sc.hex {
        let (v, range) = atof_hex(sc.mantissa, sc.exp, sc.neg, sc.trunc);
        return if range {
            Err(err(v, NumErrKind::Range))
        } else {
            Ok(v)
        };
    }
    // Hand Rust's correctly rounded parser the number Go actually reads: the
    // significant digits with Go's decimal-point position (exponent capped at
    // 10000, so "1e99999" and a 10005-zero fraction behave as in Go).
    let digits = String::from_utf8(sc.digits).expect("ASCII digits");
    let text = if digits.is_empty() {
        "0".to_string()
    } else {
        format!("0.{digits}e{}", sc.dp)
    };
    let mag: f64 = text.parse().expect("well-formed decimal");
    let v = if sc.neg { -mag } else { mag };
    if v.is_infinite() {
        return Err(err(v, NumErrKind::Range));
    }
    Ok(v)
}

/// `[+-]digits[.digits][(e|E)[+-]digits]` with at least one mantissa digit:
/// the subset of Go's grammar that Rust's `f64::from_str` reads the same way.
fn is_plain_decimal(s: &[u8]) -> bool {
    let mut i = usize::from(matches!(s.first(), Some(b'+' | b'-')));
    let start = i;
    while i < s.len() && s[i].is_ascii_digit() {
        i += 1;
    }
    let mut mant = i - start;
    if i < s.len() && s[i] == b'.' {
        i += 1;
        let f = i;
        while i < s.len() && s[i].is_ascii_digit() {
            i += 1;
        }
        mant += i - f;
    }
    if mant == 0 {
        return false;
    }
    if i < s.len() && lower(s[i]) == b'e' {
        i += 1;
        if i < s.len() && matches!(s[i], b'+' | b'-') {
            i += 1;
        }
        let e = i;
        while i < s.len() && s[i].is_ascii_digit() {
            i += 1;
        }
        if i == e {
            return false;
        }
    }
    i == s.len()
}

/// `strconv.ParseInt(s, 10, 64)`.
pub fn parse_int(s: &[u8]) -> Result<i64, (i64, NumError)> {
    let err = |v, kind| {
        (
            v,
            NumError {
                func: "ParseInt",
                num: s.to_vec(),
                kind,
            },
        )
    };
    if s.is_empty() {
        return Err(err(0, NumErrKind::Syntax));
    }
    let (neg, digits) = match s[0] {
        b'+' => (false, &s[1..]),
        b'-' => (true, &s[1..]),
        _ => (false, s),
    };
    match parse_uint_digits(digits) {
        Err(NumErrKind::Syntax) => Err(err(0, NumErrKind::Syntax)),
        Err(NumErrKind::Range) => Err(err(
            if neg { i64::MIN } else { i64::MAX },
            NumErrKind::Range,
        )),
        Ok(un) => {
            let cutoff = 1u64 << 63;
            if !neg && un >= cutoff {
                return Err(err(i64::MAX, NumErrKind::Range));
            }
            if neg && un > cutoff {
                return Err(err(i64::MIN, NumErrKind::Range));
            }
            Ok(if neg {
                (un as i64).wrapping_neg()
            } else {
                un as i64
            })
        }
    }
}

fn parse_uint_digits(s: &[u8]) -> Result<u64, NumErrKind> {
    if s.is_empty() {
        return Err(NumErrKind::Syntax);
    }
    // Go reports the first problem in scan order: "99999999999999999999.0"
    // overflows before the '.' is reached, so it is a range error, not syntax.
    let mut n: u64 = 0;
    for &c in s {
        if !c.is_ascii_digit() {
            return Err(NumErrKind::Syntax);
        }
        n = n
            .checked_mul(10)
            .and_then(|m| m.checked_add(u64::from(c - b'0')))
            .ok_or(NumErrKind::Range)?;
    }
    Ok(n)
}

/// `strconv.ParseUint(s, 10, 64)` (only success matters to go-humanize).
pub fn parse_uint(s: &[u8]) -> Option<u64> {
    parse_uint_digits(s).ok()
}

/// Go's `math.NaN()` bit pattern.
pub fn go_nan() -> f64 {
    f64::from_bits(0x7FF8_0000_0000_0001)
}

/// Shortest round-trip digits in 'f' form, with Go's tie rule.
///
/// Rust and Go both print the shortest string that parses back to `f`, but
/// when `f` lies exactly halfway between two such strings Rust rounds the last
/// digit up and Go picks the even one: 800762955373780.25 prints as
/// "…780.3" in Rust and "…780.2" in Go.
fn shortest_f(f: f64) -> String {
    let s = format!("{f}");
    let n = s
        .bytes()
        .filter(u8::is_ascii_digit)
        .skip_while(|&b| b == b'0')
        .count();
    // Cheap filter: a tie needs the exact value to have n+1 significant digits
    // ending in 5, so its correctly rounded (n+1)-digit form must end in 5.
    let probe = format!("{:.*e}", n, f.abs());
    if !probe.split('e').next().is_some_and(|m| m.ends_with('5')) {
        return s;
    }
    let exact = {
        let e = format!("{f:.1100}");
        let e = e.trim_end_matches('0');
        e.strip_suffix('.').unwrap_or(e).to_string()
    };
    let sig = |t: &str| {
        t.bytes()
            .filter(u8::is_ascii_digit)
            .skip_while(|&b| b == b'0')
            .count()
    };
    if !exact.ends_with('5') || sig(&exact) != sig(&s) + 1 {
        return s;
    }
    // Candidates: exact with the final '5' dropped (truncation), and that plus
    // one unit in its last place.
    let mut down = exact[..exact.len() - 1].to_string();
    if down.ends_with('.') {
        down.pop();
    }
    let up = increment_last_digit(&down);
    let round_trips = |t: &str| t.parse::<f64>().ok() == Some(f);
    let last_even = |t: &str| {
        t.bytes()
            .rev()
            .find(u8::is_ascii_digit)
            .is_some_and(|d| (d - b'0').is_multiple_of(2))
    };
    match (round_trips(&down), round_trips(&up)) {
        (true, true) => {
            if last_even(&down) {
                down
            } else {
                up
            }
        }
        (true, false) => down,
        (false, true) => up,
        (false, false) => s,
    }
}

fn increment_last_digit(t: &str) -> String {
    let mut b = t.as_bytes().to_vec();
    let mut i = b.len();
    loop {
        if i == 0 {
            let lead = usize::from(b.first() == Some(&b'-'));
            b.insert(lead, b'1');
            break;
        }
        i -= 1;
        match b[i] {
            b'9' => b[i] = b'0',
            b'0'..=b'8' => {
                b[i] += 1;
                break;
            }
            _ => {} // '.' or '-'
        }
    }
    String::from_utf8(b).expect("ASCII")
}

/// `strconv.FormatFloat(f, 'f', prec, 64)`; prec < 0 means shortest round-trip.
pub fn format_f(f: f64, prec: i64) -> String {
    if f.is_nan() {
        return "NaN".into();
    }
    if f.is_infinite() {
        return if f > 0.0 {
            "+Inf".into()
        } else {
            "-Inf".into()
        };
    }
    if prec < 0 {
        shortest_f(f)
    } else {
        format!("{f:.p$}", p = prec as usize)
    }
}

#[path = "isprint_table.rs"]
mod isprint_table;

/// Go's `strconv.IsPrint`, from a table generated by Go itself
/// (`harness/gen_isprint.go`): Rust has no API for "assigned and printable"
/// in Go's Unicode version, and a guess misquotes unassigned runes like U+209D.
fn is_print(c: char) -> bool {
    let u = c as u32;
    if u < 0x80 {
        return (0x20..0x7F).contains(&u);
    }
    isprint_table::PRINTABLE
        .binary_search_by(|&(lo, hi)| {
            if hi < u {
                std::cmp::Ordering::Less
            } else if lo > u {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// `strconv.Quote` over raw bytes (invalid UTF-8 becomes `\x..`).
pub fn quote(s: &[u8]) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for chunk in s.utf8_chunks() {
        for c in chunk.valid().chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\u{7}' => out.push_str("\\a"),
                '\u{8}' => out.push_str("\\b"),
                '\u{c}' => out.push_str("\\f"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                '\u{b}' => out.push_str("\\v"),
                c if is_print(c) => out.push(c),
                c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                    out.push_str(&format!("\\x{:02x}", c as u32));
                }
                c if (c as u32) < 0x10000 => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push_str(&format!("\\U{:08x}", c as u32)),
            }
        }
        for b in chunk.invalid() {
            out.push_str(&format!("\\x{b:02x}"));
        }
    }
    out.push('"');
    out
}
