//! An exact decimal with the bignumber.js behaviors i18n-js relies on
//! (default configuration: DECIMAL_PLACES 20, ROUNDING_MODE half-up,
//! EXPONENTIAL_AT [-7, 21], RANGE [-1e7, 1e7]).

const MAX_EXP: i64 = 10_000_000;
const MIN_EXP: i64 = -10_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundingMode {
    Up,
    Down,
    Ceil,
    Floor,
    HalfUp,
    HalfDown,
    HalfEven,
}

/// A BigNumber value. Finite values are `c[0].c[1]c[2]... * 10^e` with
/// `c[0] != 0`, except zero, which is `c == [0], e == 0` and keeps its sign.
#[derive(Clone, Debug, PartialEq)]
pub enum Num {
    NaN,
    Inf { neg: bool },
    Fin { neg: bool, c: Vec<u8>, e: i64 },
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    /// bignumber.js throws "Not a number".
    Invalid,
    /// A form this port leaves to the JavaScript (0x / 0b / 0o prefixes).
    Unsupported,
}

/// ECMAScript `\s`: WhiteSpace and LineTerminator.
fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// `/^-?(?:\d+(?:\.\d*)?|\.\d+)(?:e[+-]?\d+)?$/i`
fn is_numeric(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = usize::from(b.first() == Some(&b'-'));
    let int = b[i..].iter().take_while(|c| c.is_ascii_digit()).count();
    i += int;
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let frac = b[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        if int == 0 && frac == 0 {
            return false;
        }
        i += frac;
    } else if int == 0 {
        return false;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let exp = b[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        if exp == 0 {
            return false;
        }
        i += exp;
    }
    i == b.len()
}

/// `str.replace(/^\s*\+(?!-)|^\s+|\s+$/g, '')`
fn strip_whitespace_or_plus(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut start = 0;
    let ws = chars.iter().take_while(|&&c| is_js_space(c)).count();
    if ws < chars.len() && chars[ws] == '+' && chars.get(ws + 1) != Some(&'-') {
        start = ws + 1;
    } else if ws > 0 {
        start = ws;
    }
    // Then the leftmost `\s+$` at or after `start`.
    let mut end = chars.len();
    while end > start && is_js_space(chars[end - 1]) {
        end -= 1;
    }
    chars[start..end].iter().collect()
}

/// `str.replace(/(\d)_(?=\d)/g, '$1')`
fn strip_underscores(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit()
            && b.get(i + 1) == Some(&b'_')
            && b.get(i + 2).is_some_and(u8::is_ascii_digit)
        {
            out.push(b[i] as char);
            i += 2;
        } else {
            // Copy one whole character.
            let ch = s[i..].chars().next().unwrap_or('\0');
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

/// JavaScript `Number(digits)` for the exponent part, saturated: only its
/// comparison with the exponent range matters once it is huge.
fn exponent_value(s: &str) -> i64 {
    let (neg, digits) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let mut v: i64 = 0;
    for c in digits.bytes() {
        v = (v * 10 + i64::from(c - b'0')).min(1_000_000_000_000_000);
    }
    if neg {
        -v
    } else {
        v
    }
}

impl Num {
    fn zero(neg: bool) -> Num {
        Num::Fin {
            neg,
            c: vec![0],
            e: 0,
        }
    }

    /// bignumber.js `parseValidString` on a string that matched `isNumeric`.
    fn parse_valid(s: &str) -> Num {
        let (neg, s) = match s.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, s),
        };
        let dot = s.find('.');
        let mut str: String = s.replacen('.', "", 1);
        let mut e: i64;
        if let Some(i) = str.find(['e', 'E']).filter(|&i| i > 0) {
            e = dot.unwrap_or(i) as i64;
            e = e.saturating_add(exponent_value(&str[i + 1..]));
            str.truncate(i);
        } else {
            e = dot.map_or(str.len() as i64, |d| d as i64);
        }
        let lead = str.bytes().take_while(|&c| c == b'0').count();
        let trail_end = str.bytes().rposition(|c| c != b'0').map_or(0, |p| p + 1);
        if lead >= trail_end {
            return Num::zero(neg);
        }
        let digits: Vec<u8> = str.as_bytes()[lead..trail_end]
            .iter()
            .map(|c| c - b'0')
            .collect();
        e = e - lead as i64 - 1;
        if e > MAX_EXP {
            Num::Inf { neg }
        } else if e < MIN_EXP {
            Num::zero(neg)
        } else {
            Num::Fin { neg, c: digits, e }
        }
    }

    /// `new BigNumber(string)`
    pub fn parse(v: &str) -> Result<Num, ParseError> {
        if is_numeric(v) {
            return Ok(Num::parse_valid(v));
        }
        let s = strip_whitespace_or_plus(v);
        match s.as_str() {
            "Infinity" => return Ok(Num::Inf { neg: false }),
            "-Infinity" => return Ok(Num::Inf { neg: true }),
            "NaN" | "-NaN" => return Ok(Num::NaN),
            _ => {}
        }
        // /^(-?)0([xbo])(?=[^.])/i
        let b = s.as_bytes();
        let o = usize::from(b.first() == Some(&b'-'));
        if b.len() > o + 2
            && b[o] == b'0'
            && matches!(b[o + 1] | 0x20, b'x' | b'b' | b'o')
            && b[o + 2] != b'.'
        {
            return Err(ParseError::Unsupported);
        }
        let s = strip_underscores(&s);
        if is_numeric(&s) {
            return Ok(Num::parse_valid(&s));
        }
        Err(ParseError::Invalid)
    }

    /// `new BigNumber(number)`: the digits of `String(number)`.
    pub fn from_f64(v: f64) -> Num {
        if v.is_nan() {
            return Num::NaN;
        }
        if v.is_infinite() {
            return Num::Inf { neg: v < 0.0 };
        }
        let neg = v.is_sign_negative();
        if v == 0.0 {
            return Num::zero(neg);
        }
        let (digits, e) = shortest(v.abs());
        Num::Fin { neg, c: digits, e }
    }

    pub fn is_nan(&self) -> bool {
        matches!(self, Num::NaN)
    }
    pub fn is_finite(&self) -> bool {
        matches!(self, Num::Fin { .. })
    }
    pub fn is_zero(&self) -> bool {
        matches!(self, Num::Fin { c, .. } if c[0] == 0)
    }
    /// `lt(0)`
    pub fn is_negative(&self) -> bool {
        match self {
            Num::NaN => false,
            Num::Inf { neg } => *neg,
            Num::Fin { neg, c, .. } => *neg && c[0] != 0,
        }
    }
    pub fn abs(&self) -> Num {
        match self {
            Num::NaN => Num::NaN,
            Num::Inf { .. } => Num::Inf { neg: false },
            Num::Fin { c, e, .. } => Num::Fin {
                neg: false,
                c: c.clone(),
                e: *e,
            },
        }
    }
    /// `toNumber()`: `Number(this.toString())`.
    pub fn to_f64(&self) -> f64 {
        match self {
            Num::NaN => f64::NAN,
            Num::Inf { neg: true } => f64::NEG_INFINITY,
            Num::Inf { neg: false } => f64::INFINITY,
            Num::Fin { .. } => self.to_js_string().parse().unwrap_or(f64::NAN),
        }
    }
    /// `Some(k)` when the value is exactly 10^k.
    pub fn power_of_ten(&self) -> Option<i64> {
        match self {
            Num::Fin { neg: false, c, e } if c.as_slice() == [1] => Some(*e),
            _ => None,
        }
    }
    /// Multiply by 10^k (exact).
    pub fn shift(&self, k: i64) -> Num {
        match self {
            Num::Fin { neg, c, e } if c[0] != 0 => Num::Fin {
                neg: *neg,
                c: c.clone(),
                e: e + k,
            },
            other => other.clone(),
        }
    }

    /// Round to `dp` decimal places (exact).
    pub fn round_dp(&self, dp: i64, rm: RoundingMode) -> Num {
        let Num::Fin { neg, c, e } = self else {
            return self.clone();
        };
        if c[0] == 0 {
            return self.clone();
        }
        let k = e + dp + 1; // digits kept
        if k >= c.len() as i64 {
            return self.clone();
        }
        let (kept, first, more): (&[u8], u8, bool) = if k >= 0 {
            let k = k as usize;
            (&c[..k], c[k], c[k + 1..].iter().any(|&d| d != 0))
        } else {
            (&[], 0, true)
        };
        let any = first != 0 || more;
        let last_odd = kept.last().is_some_and(|d| d % 2 == 1);
        let up = match rm {
            RoundingMode::Up => any,
            RoundingMode::Down => false,
            RoundingMode::Ceil => any && !neg,
            RoundingMode::Floor => any && *neg,
            RoundingMode::HalfUp => first >= 5,
            RoundingMode::HalfDown => first > 5 || (first == 5 && more),
            RoundingMode::HalfEven => first > 5 || (first == 5 && (more || last_odd)),
        };
        let mut digits = kept.to_vec();
        let mut exp = *e;
        if up {
            if digits.is_empty() {
                return Num::Fin {
                    neg: *neg,
                    c: vec![1],
                    e: -dp,
                };
            }
            let mut i = digits.len();
            loop {
                if i == 0 {
                    digits.insert(0, 1);
                    exp += 1;
                    break;
                }
                i -= 1;
                if digits[i] == 9 {
                    digits[i] = 0;
                } else {
                    digits[i] += 1;
                    break;
                }
            }
        }
        while digits.last() == Some(&0) && digits.len() > 1 {
            digits.pop();
        }
        if digits.is_empty() || digits[0] == 0 {
            return Num::zero(*neg);
        }
        Num::Fin {
            neg: *neg,
            c: digits,
            e: exp,
        }
    }

    fn coeff(&self) -> String {
        match self {
            Num::Fin { c, .. } => c.iter().map(|d| char::from(b'0' + d)).collect(),
            _ => String::new(),
        }
    }

    /// `toString()`
    pub fn to_js_string(&self) -> String {
        match self {
            Num::NaN => "NaN".into(),
            Num::Inf { neg } => if *neg { "-Infinity" } else { "Infinity" }.into(),
            Num::Fin { neg, c, e } => {
                let s = self.coeff();
                let body = if *e <= -7 || *e >= 21 {
                    to_exponential(&s, *e)
                } else {
                    to_fixed_point(&s, *e)
                };
                if *neg && c[0] != 0 {
                    format!("-{body}")
                } else {
                    body
                }
            }
        }
    }

    /// `toFixed(dp, rm)`; `Err` carries bignumber.js's error message.
    // Not `(-1e9..=1e9).contains(&dp)`: NaN must give "not an integer", as in
    // bignumber.js, and `contains` would call it out of range.
    #[allow(clippy::manual_range_contains)]
    pub fn to_fixed(&self, dp: f64, rm: RoundingMode) -> Result<String, String> {
        if dp < -1e9 || dp > 1e9 || dp != dp.floor() {
            let why = if dp < -1e9 || dp > 1e9 {
                "out of range"
            } else {
                "not an integer"
            };
            return Err(format!(
                "[BigNumber Error] Argument {why}: {}",
                js_number_to_string(dp)
            ));
        }
        let Num::Fin { neg, c, .. } = self else {
            return Ok(self.to_js_string());
        };
        let c0 = c[0];
        let dp = dp as i64;
        let r = self.round_dp(dp, rm);
        let Num::Fin { e, .. } = &r else {
            return Ok(r.to_js_string());
        };
        let mut s = to_fixed_point(&r.coeff(), *e);
        if dp > 0 {
            let have = s.find('.').map_or(0, |p| s.len() - p - 1) as i64;
            if have == 0 {
                s.push('.');
            }
            for _ in have..dp {
                s.push('0');
            }
        }
        Ok(if *neg && c0 != 0 { format!("-{s}") } else { s })
    }
}

fn to_exponential(s: &str, e: i64) -> String {
    let m = if s.len() > 1 {
        format!("{}.{}", &s[..1], &s[1..])
    } else {
        s.to_string()
    };
    if e < 0 {
        format!("{m}e{e}")
    } else {
        format!("{m}e+{e}")
    }
}

fn to_fixed_point(s: &str, e: i64) -> String {
    let len = s.len() as i64;
    if e < 0 {
        format!("0.{}{s}", "0".repeat((-e - 1) as usize))
    } else if e + 1 > len {
        format!("{s}{}", "0".repeat((e + 1 - len) as usize))
    } else if e + 1 < len {
        format!("{}.{}", &s[..(e + 1) as usize], &s[(e + 1) as usize..])
    } else {
        s.to_string()
    }
}

/// Shortest round-trip digits of a positive finite double and the exponent of
/// the first digit (the digits JavaScript's `String(number)` prints).
fn shortest(v: f64) -> (Vec<u8>, i64) {
    // Rust's `{:e}` is shortest-round-trip too, but breaks exact ties upward;
    // ECMAScript Number::toString picks the even digit (1390513421501964.25
    // prints as ...964.2 in JS, ...964.3 in Rust), so use a Ryu port that
    // follows the ECMAScript rule.
    let mut buf = ryu_js::Buffer::new();
    let s = buf.format_finite(v);
    let (m, e) = s.split_once('e').unwrap_or((s, "0"));
    let e: i64 = e.trim_start_matches('+').parse().unwrap_or(0);
    let (int, frac) = m.split_once('.').unwrap_or((m, ""));
    let mut digits: Vec<u8> = int.bytes().chain(frac.bytes()).map(|c| c - b'0').collect();
    let mut exp = e + int.len() as i64 - 1;
    while digits.len() > 1 && digits[0] == 0 {
        digits.remove(0);
        exp -= 1;
    }
    while digits.len() > 1 && digits[digits.len() - 1] == 0 {
        digits.pop();
    }
    (digits, exp)
}

/// JavaScript `Number::toString(v)`.
pub fn js_number_to_string(v: f64) -> String {
    if v.is_nan() {
        return "NaN".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if v == 0.0 {
        return "0".into();
    }
    let sign = if v < 0.0 { "-" } else { "" };
    let (d, e) = shortest(v.abs());
    let s: String = d.iter().map(|x| char::from(b'0' + x)).collect();
    let k = s.len() as i64;
    let n = e + 1;
    let body = if k <= n && n <= 21 {
        format!("{s}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &s[..n as usize], &s[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{s}", "0".repeat((-n) as usize))
    } else {
        let m = if k > 1 {
            format!("{}.{}", &s[..1], &s[1..])
        } else {
            s.clone()
        };
        if n - 1 < 0 {
            format!("{m}e{}", n - 1)
        } else {
            format!("{m}e+{}", n - 1)
        }
    };
    format!("{sign}{body}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> String {
        Num::parse(s)
            .map(|n| n.to_js_string())
            .unwrap_or_else(|e| format!("{e:?}"))
    }

    #[test]
    fn shortest_ties_to_even_like_js() {
        assert_eq!(
            js_number_to_string(-1390513421501964.2),
            "-1390513421501964.2"
        );
        assert_eq!(js_number_to_string(1e21), "1e+21");
        assert_eq!(js_number_to_string(1.5e-7), "1.5e-7");
        assert_eq!(js_number_to_string(0.000001), "0.000001");
        assert_eq!(js_number_to_string(123456789.0), "123456789");
    }

    #[test]
    fn parsing_matches_bignumber() {
        for (i, o) in [
            ("1", "1"),
            ("+1", "1"),
            (" 1", "1"),
            ("1.", "1"),
            ("-.5", "-0.5"),
            ("1e+5", "100000"),
            ("1e-5", "0.00001"),
            ("1.5e", "Invalid"),
            ("0x1f", "Unsupported"),
            ("1_000", "1000"),
            ("+Infinity", "Infinity"),
            ("infinity", "Invalid"),
            ("", "Invalid"),
            ("1e1000000000", "Infinity"),
            ("1e-1000000000", "0"),
            ("0.0000001", "1e-7"),
            ("1e21", "1e+21"),
            ("-0", "0"),
            ("00012", "12"),
            ("+ 5", "Invalid"),
            ("+-5", "Invalid"),
        ] {
            assert_eq!(p(i), o, "{i:?}");
        }
        assert_eq!(Num::from_f64(0.1).to_js_string(), "0.1");
        assert_eq!(Num::from_f64(1e21).to_js_string(), "1e+21");
        assert_eq!(Num::from_f64(5e-324).to_js_string(), "5e-324");
    }

    #[test]
    fn to_fixed_matches_bignumber() {
        let f = |s: &str, dp: f64, rm| Num::parse(s).unwrap().to_fixed(dp, rm).unwrap();
        assert_eq!(f("-0", 2.0, RoundingMode::HalfUp), "0.00");
        assert_eq!(f("-0.001", 2.0, RoundingMode::HalfUp), "-0.00");
        assert_eq!(
            f("1e21", 2.0, RoundingMode::HalfUp),
            "1000000000000000000000.00"
        );
        assert_eq!(f("123.455", 2.0, RoundingMode::HalfUp), "123.46");
        assert_eq!(f("-123.455", 2.0, RoundingMode::Ceil), "-123.45");
        assert_eq!(f("2.5", 0.0, RoundingMode::HalfEven), "2");
        assert_eq!(f("0.005", 2.0, RoundingMode::HalfUp), "0.01");
        assert_eq!(f("999.995", 2.0, RoundingMode::HalfUp), "1000.00");
        assert_eq!(
            Num::parse("1")
                .unwrap()
                .to_fixed(2.5, RoundingMode::HalfUp)
                .unwrap_err(),
            "[BigNumber Error] Argument not an integer: 2.5"
        );
        assert_eq!(js_number_to_string(1.5e-7), "1.5e-7");
        assert_eq!(
            js_number_to_string(123456789012345680000.0),
            "123456789012345680000"
        );
    }
}
