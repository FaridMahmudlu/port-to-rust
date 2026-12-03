//! Port of `com.vdurmont.semver4j.Semver`'s constructor: the version parser.
//!
//! The result is expressed as ranges of the input (UTF-16 code units), so the
//! Java side builds every `String` with `substring` and nothing is converted.
//! Java semantics kept: `String.trim()` (code units <= U+0020),
//! `String.split` (regex, limit 0: trailing empty strings dropped),
//! `Integer.valueOf` (sign, any BMP Nd digit, 32-bit overflow).

mod tables;

/// `Semver.SemverType`, by ordinal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemverType {
    Strict,
    Loose,
    Npm,
    Cocoapods,
    Ivy,
}

impl SemverType {
    pub fn from_ordinal(o: i32) -> Option<SemverType> {
        Some(match o {
            0 => SemverType::Strict,
            1 => SemverType::Loose,
            2 => SemverType::Npm,
            3 => SemverType::Cocoapods,
            4 => SemverType::Ivy,
            _ => return None,
        })
    }
}

/// A half-open range `start..end` of the original string.
pub type Span = (usize, usize);

/// The `SemverException` the constructor throws. Messages that quote the
/// value end with `value` (the trimmed string).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// "The build cannot be empty."
    EmptyBuild,
    /// "Invalid version (no major version): " + value
    NoMajor,
    /// "Invalid version (no minor version): " + value
    NoMinor,
    /// "Invalid version (no patch version): " + value
    NoPatch,
    /// "The version is invalid: " + value
    Invalid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    /// `this.value`
    pub value: Span,
    pub major: i32,
    pub minor: Option<i32>,
    pub patch: Option<i32>,
    pub suffix: Vec<Span>,
    pub build: Option<Span>,
}

const PLUS: u16 = b'+' as u16;
const MINUS: u16 = b'-' as u16;
const DOT: u16 = b'.' as u16;

/// `String.trim()`: code units <= U+0020 at both ends.
fn trim(s: &[u16], (mut a, mut b): Span) -> Span {
    while a < b && s[a] <= 0x20 {
        a += 1;
    }
    while b > a && s[b - 1] <= 0x20 {
        b -= 1;
    }
    (a, b)
}

/// `str.split(regex)` for a one-character literal regex, limit 0: no match
/// gives the whole string; otherwise trailing empty strings are removed.
fn split(s: &[u16], (a, b): Span, sep: u16) -> Vec<Span> {
    let mut out = Vec::new();
    let mut start = a;
    for (i, &c) in s.iter().enumerate().take(b).skip(a) {
        if c == sep {
            out.push((start, i));
            start = i + 1;
        }
    }
    if out.is_empty() {
        return vec![(a, b)];
    }
    out.push((start, b));
    while out.last().is_some_and(|&(x, y)| x == y) {
        out.pop();
    }
    out
}

/// `Character.digit(c, 10)`
fn digit(c: u16) -> Option<i64> {
    if (0x30..=0x39).contains(&c) {
        return Some(i64::from(c - u16::from(b'0')));
    }
    let i = tables::DIGIT_RUNS.partition_point(|&(_, last)| last < c);
    tables::DIGIT_RUNS
        .get(i)
        .filter(|&&(first, _)| first <= c)
        .map(|&(first, _)| i64::from(c - first))
}

/// `Integer.valueOf(s)` / `Integer.parseInt(s, 10)`; `None` for
/// `NumberFormatException`.
fn parse_int(s: &[u16], (a, b): Span) -> Option<i32> {
    let t = &s[a..b];
    let (neg, digits) = match t.first() {
        Some(&MINUS) => (true, &t[1..]),
        Some(&PLUS) => (false, &t[1..]),
        _ => (false, t),
    };
    if digits.is_empty() {
        return None;
    }
    let mut n: i64 = 0;
    for &c in digits {
        n = n * 10 + digit(c)?;
        if n > 1 << 31 {
            return None;
        }
    }
    let n = if neg { -n } else { n };
    i32::try_from(n).ok()
}

fn eq_ascii_ignore_case(s: &[u16], (a, b): Span, x: u8) -> bool {
    b == a + 1
        && (s[a] == u16::from(x.to_ascii_lowercase()) || s[a] == u16::from(x.to_ascii_uppercase()))
}

/// `new Semver(value, type)`: `s` is the original string.
pub fn parse(s: &[u16], ty: SemverType) -> Result<Parsed, (ParseError, Span)> {
    let mut v = trim(s, (0, s.len()));
    if ty == SemverType::Npm
        && v.0 < v.1
        && (s[v.0] == u16::from(b'v') || s[v.0] == u16::from(b'V'))
    {
        v = trim(s, (v.0 + 1, v.1));
    }
    let value = v;
    let err = |e: ParseError| Err((e, value));
    let (a, b) = value;

    // hasPreRelease: a '-' before any '+'
    let plus = s[a..b].iter().position(|&c| c == PLUS);
    let hyphen = s[a..b].iter().position(|&c| c == MINUS);
    let tokens: Vec<Span> = match hyphen {
        Some(h) if plus.is_none_or(|p| h < p) => vec![(a, a + h), (a + h + 1, b)],
        _ => vec![(a, b)],
    };

    let mut build: Option<Span> = None;
    let main_tokens = if tokens.len() == 1 {
        let t0 = tokens[0];
        if t0.1 > t0.0 && s[t0.1 - 1] == PLUS {
            return err(ParseError::EmptyBuild);
        }
        let tmp = split(s, t0, PLUS);
        let Some(&first) = tmp.first() else {
            return err(ParseError::Invalid);
        };
        if tmp.len() == 2 {
            build = Some(tmp[1]);
        }
        split(s, first, DOT)
    } else {
        split(s, tokens[0], DOT)
    };

    let Some(major) = main_tokens.first().and_then(|&t| parse_int(s, t)) else {
        return err(ParseError::NoMajor);
    };
    let wildcard =
        |t: Span| eq_ascii_ignore_case(s, t, b'x') || (t.1 == t.0 + 1 && s[t.0] == u16::from(b'*'));
    let part = |i: usize, e: ParseError| -> Result<Option<i32>, ParseError> {
        match main_tokens.get(i) {
            None if ty == SemverType::Strict => Err(e),
            None => Ok(None),
            Some(&t) => match parse_int(s, t) {
                Some(n) => Ok(Some(n)),
                None if ty == SemverType::Npm && wildcard(t) => Ok(None),
                None => Err(e),
            },
        }
    };
    let minor = match part(1, ParseError::NoMinor) {
        Ok(m) => m,
        Err(e) => return err(e),
    };
    let patch = match part(2, ParseError::NoPatch) {
        Ok(p) => p,
        Err(e) => return err(e),
    };

    let mut suffix = Vec::new();
    if let Some(&t1) = tokens.get(1) {
        if t1.1 > t1.0 && s[t1.1 - 1] == PLUS {
            return err(ParseError::EmptyBuild);
        }
        let tmp = split(s, t1, PLUS);
        if tmp.len() == 2 {
            suffix = split(s, tmp[0], DOT);
            build = Some(tmp[1]);
        } else {
            suffix = split(s, t1, DOT);
        }
    }

    // validate(type)
    if ty == SemverType::Strict && minor.is_none() {
        return err(ParseError::NoMinor);
    }
    if ty == SemverType::Strict && patch.is_none() {
        return err(ParseError::NoPatch);
    }
    Ok(Parsed {
        value,
        major,
        minor,
        patch,
        suffix,
        build,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }
    fn txt(s: &[u16], (a, b): Span) -> String {
        String::from_utf16_lossy(&s[a..b])
    }

    #[test]
    fn strict() {
        let s = u(" 1.2.3-beta.4+sha.1 ");
        let p = parse(&s, SemverType::Strict).unwrap();
        assert_eq!(txt(&s, p.value), "1.2.3-beta.4+sha.1");
        assert_eq!((p.major, p.minor, p.patch), (1, Some(2), Some(3)));
        assert_eq!(
            p.suffix.iter().map(|&t| txt(&s, t)).collect::<Vec<_>>(),
            ["beta", "4"]
        );
        assert_eq!(txt(&s, p.build.unwrap()), "sha.1");
        assert_eq!(
            parse(&u("1.2"), SemverType::Strict).unwrap_err().0,
            ParseError::NoPatch
        );
        assert_eq!(
            parse(&u("1.2.3+"), SemverType::Strict).unwrap_err().0,
            ParseError::EmptyBuild
        );
        assert_eq!(
            parse(&u("."), SemverType::Loose).unwrap_err().0,
            ParseError::NoMajor
        );
    }

    #[test]
    fn java_semantics() {
        // Integer.valueOf takes any Nd digit and a sign
        let s = u("\u{0661}.2.\u{FF13}");
        let p = parse(&s, SemverType::Strict).unwrap();
        assert_eq!((p.major, p.minor, p.patch), (1, Some(2), Some(3)));
        assert_eq!(
            parse(&u("2147483648.0.0"), SemverType::Strict)
                .unwrap_err()
                .0,
            ParseError::NoMajor
        );
        assert_eq!(
            parse(&u("-2147483648.0.0"), SemverType::Strict)
                .unwrap_err()
                .0,
            ParseError::NoMajor
        );
        let p = parse(&u("v 1.x"), SemverType::Npm).unwrap();
        assert_eq!((p.major, p.minor, p.patch), (1, None, None));
        // split drops trailing empty strings: "1.2.3." parses
        assert!(parse(&u("1.2.3."), SemverType::Strict).is_ok());
    }
}
