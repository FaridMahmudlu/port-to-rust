//! Port of [i18n-js](https://github.com/fnando/i18n)'s number formatting:
//! `formatNumber` (with `roundNumber`, `parseBigNumber`, `expandRoundMode`)
//! and `numberToDelimited`.
//!
//! The JavaScript computes with bignumber.js, so this crate carries an exact
//! decimal type with bignumber.js's parsing, `toString` and `toFixed`. Inputs
//! the port does not model come back as [`Outcome::Fallback`] and the binding
//! runs the original JavaScript for them.

mod decimal;
pub use decimal::{Num, RoundingMode};

/// Why a call did not produce a string.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// The JavaScript throws `new Error(message)`.
    Throw(String),
    /// Not modeled here: run the original JavaScript.
    Fallback,
}

/// The `input` of the JavaScript functions, as the binding passes it.
#[derive(Debug, Clone)]
pub enum Input {
    Number(f64),
    /// A string, or a BigNumber passed as its `toString()`.
    Str(String),
}

impl Input {
    /// `input.toString()`
    fn to_js_string(&self) -> String {
        match self {
            Input::Number(v) => decimal::js_number_to_string(*v),
            Input::Str(s) => s.clone(),
        }
    }
}

/// `parseBigNumber(input, raise)`
fn parse_big_number(input: &Input, raise: bool) -> Result<Num, Outcome> {
    match input {
        Input::Number(v) => Ok(Num::from_f64(*v)),
        Input::Str(s) => match Num::parse(s) {
            Ok(n) => Ok(n),
            Err(decimal::ParseError::Unsupported) => Err(Outcome::Fallback),
            Err(decimal::ParseError::Invalid) if raise => Err(Outcome::Throw(format!(
                "\"{s}\" is not a valid numeric value"
            ))),
            Err(decimal::ParseError::Invalid) => Ok(Num::NaN),
        },
    }
}

/// `expandRoundMode(roundMode)` for a string key; `None` for keys that hit
/// `Object.prototype` members (the JavaScript then fails in odd ways).
pub fn expand_round_mode(key: &str) -> Option<RoundingMode> {
    use RoundingMode::*;
    Some(match key {
        "up" => Up,
        "down" | "truncate" => Down,
        "halfUp" | "default" => HalfUp,
        "halfDown" => HalfDown,
        "halfEven" | "banker" => HalfEven,
        "ceiling" | "ceil" => Ceil,
        "floor" => Floor,
        "constructor"
        | "__proto__"
        | "toString"
        | "toLocaleString"
        | "valueOf"
        | "hasOwnProperty"
        | "isPrototypeOf"
        | "propertyIsEnumerable"
        | "__defineGetter__"
        | "__defineSetter__"
        | "__lookupGetter__"
        | "__lookupSetter__" => return None,
        _ => HalfUp,
    })
}

/// Options of `formatNumber`, as the binding reads them.
#[derive(Debug, Clone)]
pub struct FormatOptions {
    pub raise: bool,
    /// `null` or a number.
    pub precision: Option<f64>,
    pub significant: bool,
    pub round_mode: String,
    /// `options.format` (`None` when null or undefined).
    pub format: Option<String>,
    pub negative_format: Option<String>,
    /// `String(options.delimiter)`, with `undefined` already turned into `,`
    /// (what `Array.prototype.join` does with it).
    pub delimiter: String,
    /// `options.separator` when truthy, as a string.
    pub separator: Option<String>,
    pub strip_insignificant_zeros: bool,
    /// `String(options.unit)` (so `undefined` is `"undefined"`).
    pub unit: String,
}

/// `Math.floor(Math.log10(numeric.abs().toNumber()) + 1)`, 1 for zero: a
/// float computation inside an otherwise exact pipeline.
fn digit_count(n: &Num) -> f64 {
    if n.is_zero() {
        return 1.0;
    }
    (n.abs().to_f64().log10() + 1.0).floor()
}

/// `roundNumber(numeric, options)`
pub fn round_number(
    n: &Num,
    precision: Option<f64>,
    significant: bool,
    round_mode: &str,
) -> Result<String, Outcome> {
    let precision = match precision {
        Some(p) if significant && p > 0.0 => Some(p - digit_count(n)),
        p => p,
    };
    let Some(precision) = precision else {
        return Ok(n.to_js_string());
    };
    let rm = expand_round_mode(round_mode).ok_or(Outcome::Fallback)?;
    if !precision.is_finite() {
        return Err(Outcome::Fallback);
    }
    if precision >= 0.0 {
        return n.to_fixed(precision, rm).map_err(Outcome::Throw);
    }
    // 10 ** Math.abs(precision) as a double, then BigNumber(that double):
    // exact only when its shortest form is 1e<k>.
    let k = -precision;
    // `10 ** k` in the original is V8's pow, which is not correctly rounded
    // (10 ** 26 !== 1e26). Up to 1e22 every power of ten is an exact double
    // and every engine returns it; beyond that the original's result depends
    // on the engine, so leave it to the original.
    if k > 22.0 {
        return Err(Outcome::Fallback);
    }
    let rounder = Num::from_f64(10f64.powf(k));
    let Some(shift) = rounder.power_of_ten() else {
        return Err(Outcome::Fallback);
    };
    // numeric.div(rounder): DECIMAL_PLACES 20, ROUND_HALF_UP; then toFixed(0).
    let q = n.shift(-shift).round_dp(20, RoundingMode::HalfUp);
    let fixed = q.to_fixed(0.0, rm).map_err(Outcome::Throw)?;
    let back = Num::parse(&fixed).map_err(|_| Outcome::Fallback)?;
    Ok(back.shift(shift).to_js_string())
}

/// `str.replace(pattern, replacement)` for a string pattern: first occurrence,
/// with the `$$ $& $\` $'` substitutions of GetSubstitution.
pub fn js_replace_first(s: &str, pattern: &str, replacement: &str) -> String {
    let Some(pos) = s.find(pattern) else {
        return s.to_string();
    };
    let mut out = String::with_capacity(s.len() + replacement.len());
    out.push_str(&s[..pos]);
    let mut chars = replacement.char_indices().peekable();
    while let Some((_, c)) = chars.next() {
        if c != '$' {
            out.push(c);
            continue;
        }
        match chars.peek().map(|&(_, n)| n) {
            Some('$') => {
                out.push('$');
                chars.next();
            }
            Some('&') => {
                out.push_str(pattern);
                chars.next();
            }
            Some('`') => {
                out.push_str(&s[..pos]);
                chars.next();
            }
            Some('\'') => {
                out.push_str(&s[pos + pattern.len()..]);
                chars.next();
            }
            _ => out.push('$'),
        }
    }
    out.push_str(&s[pos + pattern.len()..]);
    out
}

/// JavaScript `String.prototype.substr(start, length)` on ASCII text.
fn substr(s: &str, start: usize, len: usize) -> &str {
    let a = start.min(s.len());
    let b = (a + len).min(s.len());
    &s[a..b]
}

/// `formatNumber(input, options)`
pub fn format_number(input: &Input, o: &FormatOptions) -> Result<String, Outcome> {
    let original = parse_big_number(input, o.raise)?;
    let rounded = round_number(&original, o.precision, o.significant, &o.round_mode)?;
    let numeric = Num::parse(&rounded).unwrap_or(Num::NaN);
    let is_negative = numeric.is_negative();
    let is_zero = numeric.is_zero();
    let (whole0, significand0) = match rounded.split_once('.') {
        Some((w, s)) => (w.to_string(), Some(s.to_string())),
        None => (rounded.clone(), None),
    };
    let positive_format = o.format.clone().unwrap_or_else(|| "%n".into());
    let negative_format = o
        .negative_format
        .clone()
        .unwrap_or_else(|| format!("-{positive_format}"));
    let format = if is_negative && !is_zero {
        negative_format
    } else {
        positive_format
    };
    // whole.replace("-", ""): the first '-' only (an exponent's '-' survives
    // when there is no sign).
    let mut whole = whole0.replacen('-', "", 1);
    let mut buffer: Vec<String> = Vec::new();
    while !whole.is_empty() {
        let len = whole.len();
        buffer.insert(0, substr(&whole, len.saturating_sub(3), 3).to_string());
        whole = substr(&whole, 0, len.saturating_sub(3)).to_string();
    }
    let whole = buffer.concat();
    let mut formatted = buffer.join(&o.delimiter);
    let mut significand: Option<String> = if o.significant {
        match (significand0, o.precision) {
            (s, None) => s,
            (s, _) if whole == "0" => s,
            (s, Some(p)) => {
                let limit = (p - whole.len() as f64).max(0.0);
                // substr's length goes through ToIntegerOrInfinity.
                let limit = if limit.is_nan() {
                    0
                } else {
                    limit.min(usize::MAX as f64) as usize
                };
                Some(substr(&s.unwrap_or_default(), 0, limit).to_string())
            }
        }
    } else {
        Some(significand0.unwrap_or_else(|| {
            let n = o.precision.unwrap_or(0.0);
            "0".repeat(if n >= 1.0 { n as usize } else { 0 })
        }))
    };
    if o.strip_insignificant_zeros {
        if let Some(s) = significand.as_mut().filter(|s| !s.is_empty()) {
            *s = s.trim_end_matches('0').to_string();
        }
    }
    if original.is_nan() {
        formatted = input.to_js_string();
    }
    if let Some(s) = significand.filter(|s| !s.is_empty()) {
        if original.is_finite() {
            formatted.push_str(o.separator.as_deref().unwrap_or("."));
            formatted.push_str(&s);
        }
    }
    let with_number = js_replace_first(&format, "%n", &formatted);
    Ok(js_replace_first(&with_number, "%u", &o.unit))
}

/// `numberToDelimited(input, options)` with the default `delimiterPattern`
/// (`/(\d)(?=(\d\d\d)+(?!\d))/g`); the binding sends any other pattern to the
/// JavaScript. `delimiter` is already `String(options.delimiter)`, `separator`
/// is `options.separator` as `join` sees it (`undefined` is `,`).
pub fn number_to_delimited(
    input: &Input,
    raise: bool,
    delimiter: &str,
    separator: &str,
) -> Result<String, Outcome> {
    let n = parse_big_number(input, raise)?;
    if !n.is_finite() {
        return Ok(input.to_js_string());
    }
    let s = n.to_js_string();
    let (left, right) = match s.split_once('.') {
        Some((l, r)) => (l, r),
        None => (s.as_str(), ""),
    };
    let b = left.as_bytes();
    let mut out = String::with_capacity(left.len() * 2);
    for (i, &c) in b.iter().enumerate() {
        out.push(c as char);
        if c.is_ascii_digit() {
            let after = b[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
            if after > 0 && after % 3 == 0 {
                out.push_str(delimiter);
            }
        }
    }
    // [left, right].filter(Boolean).join(separator)
    let parts: Vec<&str> = [out.as_str(), right]
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect();
    Ok(parts.join(separator))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> FormatOptions {
        FormatOptions {
            raise: false,
            precision: Some(3.0),
            significant: false,
            round_mode: "default".into(),
            format: None,
            negative_format: None,
            delimiter: ",".into(),
            separator: None,
            strip_insignificant_zeros: false,
            unit: String::new(),
        }
    }

    #[test]
    fn format_number_basics() {
        assert_eq!(
            format_number(&Input::Number(1234567.891), &opts()).unwrap(),
            "1,234,567.891"
        );
        // -0.000 is zero, so the positive format applies and the sign is dropped.
        assert_eq!(
            format_number(&Input::Number(-0.0001), &opts()).unwrap(),
            "0.000"
        );
        let o = FormatOptions {
            format: Some("%u%n".into()),
            unit: "$".into(),
            precision: Some(2.0),
            ..opts()
        };
        assert_eq!(
            format_number(&Input::Str("-1234.567".into()), &o).unwrap(),
            "-$1,234.57"
        );
        assert_eq!(js_replace_first("%n", "%n", "a$&b"), "a%nb");
    }

    #[test]
    fn delimited() {
        assert_eq!(
            number_to_delimited(&Input::Number(12345678.05), false, ",", ".").unwrap(),
            "12,345,678.05"
        );
        assert_eq!(
            number_to_delimited(&Input::Str("abc".into()), false, ",", ".").unwrap(),
            "abc"
        );
    }
}
