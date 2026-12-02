//! Rust port of the algorithmic core of python-semver's `Version` class
//! (`src/semver/version.py` @ 72734e6).
//!
//! The functions reproduce Python semantics exactly:
//! - `\d` in the original's non-ASCII regexes and `str.isdecimal()` mean Unicode `Nd`
//!   digits (table generated from the same Python's `unicodedata`, see [`UNIDATA_VERSION`]);
//! - `int()` of such digits and `str(n + 1)` are done on decimal strings, so values are
//!   unbounded like Python ints;
//! - slicing and lengths are in code points (`char`s), as in Python `str`;
//! - Python regex `$` also matches before a final `\n`, and `.` does not match `\n`.
//!
//! Python-level behavior (classes, `int()` coercion, warnings, operator dispatch) stays in
//! the Python shell; see the case study's `harness/version.patch`.

#![forbid(unsafe_code)]

use std::cmp::Ordering;
use std::sync::LazyLock;

mod nd_table;
pub use nd_table::UNIDATA_VERSION;

/// Decimal value of a Unicode `Nd` character (`unicodedata.decimal`), else `None`.
#[must_use]
pub fn decimal(c: char) -> Option<u32> {
    let cp = u32::from(c);
    let i = nd_table::ND_ZEROS.partition_point(|&z| z <= cp);
    let zero = *nd_table::ND_ZEROS.get(i.checked_sub(1)?)?;
    (cp - zero < 10).then_some(cp - zero)
}

/// Python `str.isdecimal()` (false for the empty string).
#[must_use]
pub fn is_decimal(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| decimal(c).is_some())
}

/// `str(int(digits) + 1)` for a non-empty string of Unicode decimal digits.
#[must_use]
pub fn increment_decimal(digits: &str) -> String {
    let ascii: String = digits
        .chars()
        .filter_map(decimal)
        .filter_map(|d| char::from_digit(d, 10))
        .collect();
    let trimmed = ascii.trim_start_matches('0');
    let mut out: Vec<u8> = trimmed.bytes().collect();
    let mut carry = true;
    for b in out.iter_mut().rev() {
        if *b == b'9' {
            *b = b'0';
        } else {
            *b += 1;
            carry = false;
            break;
        }
    }
    if carry {
        out.insert(0, b'1');
    }
    String::from_utf8(out).unwrap_or_default()
}

// ------------------------------------------------------------------ parsing

/// Parts captured by `Version._REGEX` (strings, so integers stay unbounded).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parts<'a> {
    /// `major` digits.
    pub major: &'a str,
    /// `minor` digits (absent only in optional mode).
    pub minor: Option<&'a str>,
    /// `patch` digits (absent only in optional mode).
    pub patch: Option<&'a str>,
    /// Pre-release.
    pub prerelease: Option<&'a str>,
    /// Build metadata.
    pub build: Option<&'a str>,
}

const PRE_ID: &str = r"(?:0|[1-9][0-9]*|[0-9]*[a-zA-Z-][0-9a-zA-Z-]*)";
const BUILD_ID: &str = r"[0-9a-zA-Z-]+";

fn version_regex(opt: &str) -> Option<regex::Regex> {
    // Ported from: Version._REGEX_TEMPLATE (re.VERBOSE | re.ASCII; `\Z` = end of input).
    // `opt` is "" for `_REGEX` and "?" for `_REGEX_OPTIONAL_MINOR_AND_PATCH`.
    regex::Regex::new(&format!(
        r"^(?P<major>0|[1-9][0-9]*)(?:\.(?P<minor>0|[1-9][0-9]*)(?:\.(?P<patch>0|[1-9][0-9]*)){opt}){opt}(?:-(?P<prerelease>{PRE_ID}(?:\.{PRE_ID})*))?(?:\+(?P<build>{BUILD_ID}(?:\.{BUILD_ID})*))?\z"
    ))
    .ok()
}

static REGEX: LazyLock<Option<regex::Regex>> = LazyLock::new(|| version_regex(""));
static REGEX_OPTIONAL: LazyLock<Option<regex::Regex>> = LazyLock::new(|| version_regex("?"));

/// `Version._REGEX.match` / `_REGEX_OPTIONAL_MINOR_AND_PATCH.match`.
#[must_use]
pub fn parse_parts(version: &str, optional_minor_and_patch: bool) -> Option<Parts<'_>> {
    let re = if optional_minor_and_patch {
        &*REGEX_OPTIONAL
    } else {
        &*REGEX
    };
    let caps = re.as_ref()?.captures(version)?;
    let get = |n: &str| caps.name(n).map(|m| m.as_str());
    Some(Parts {
        major: get("major")?,
        minor: get("minor"),
        patch: get("patch"),
        prerelease: get("prerelease"),
        build: get("build"),
    })
}

/// Which identifier grammar to validate against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentifierKind {
    /// `Version._PRERELEASE_IDENTIFIER`.
    Prerelease,
    /// `Version._BUILD_IDENTIFIER`.
    Build,
}

fn is_prerelease_identifier(s: &str) -> bool {
    let b = s.as_bytes();
    if s == "0" {
        return true;
    }
    if !b.is_empty() && b.iter().all(u8::is_ascii_digit) {
        return b.first() != Some(&b'0'); // [1-9]\d*
    }
    // \d*[a-zA-Z-][0-9a-zA-Z-]*  ==  non-empty, all [0-9a-zA-Z-], at least one non-digit
    !b.is_empty()
        && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'-')
        && b.iter().any(|c| !c.is_ascii_digit())
}

fn is_build_identifier(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
}

/// `Version._validate_identifiers`: every dot-separated identifier must `fullmatch`.
#[must_use]
pub fn identifiers_valid(value: &str, kind: IdentifierKind) -> bool {
    value.split('.').all(|id| match kind {
        IdentifierKind::Prerelease => is_prerelease_identifier(id),
        IdentifierKind::Build => is_build_identifier(id),
    })
}

// ------------------------------------------------------------------ comparison

/// `Version._prerelease_key(identifier)`: `(0, len, digits)` for decimal identifiers
/// (Unicode digits normalized to ASCII, leading zeros stripped), else `(1, 0, identifier)`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PrereleaseKey {
    /// 0 = numeric, 1 = alphanumeric.
    pub kind: u8,
    /// Length of the normalized number (0 for alphanumeric).
    pub len: usize,
    /// Normalized digits or the identifier itself.
    pub text: String,
}

/// See [`PrereleaseKey`].
#[must_use]
pub fn prerelease_key(identifier: &str) -> PrereleaseKey {
    if !is_decimal(identifier) {
        return PrereleaseKey {
            kind: 1,
            len: 0,
            text: identifier.to_owned(),
        };
    }
    let ascii: String = identifier
        .chars()
        .filter_map(decimal)
        .filter_map(|d| char::from_digit(d, 10))
        .collect();
    let trimmed = ascii.trim_start_matches('0');
    let normalized = if trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    };
    PrereleaseKey {
        kind: 0,
        len: normalized.chars().count(),
        text: normalized,
    }
}

fn ordering_to_int(o: Ordering) -> i32 {
    match o {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

/// `Version._nat_cmp(a, b)` (`None` and `""` both mean "no prerelease").
#[must_use]
pub fn nat_cmp(a: Option<&str>, b: Option<&str>) -> i32 {
    let a_parts: Vec<PrereleaseKey> = a.unwrap_or("").split('.').map(prerelease_key).collect();
    let b_parts: Vec<PrereleaseKey> = b.unwrap_or("").split('.').map(prerelease_key).collect();
    for (x, y) in a_parts.iter().zip(&b_parts) {
        // String order in Rust (UTF-8 bytes) equals Python's code point order.
        let c = x.cmp(y);
        if c != Ordering::Equal {
            return ordering_to_int(c);
        }
    }
    ordering_to_int(a_parts.len().cmp(&b_parts.len()))
}

/// The prerelease part of `Version.compare` (after major/minor/patch are equal).
/// Python truthiness: `None` and `""` are falsy.
#[must_use]
pub fn compare_prerelease(rc1: Option<&str>, rc2: Option<&str>) -> i32 {
    if rc1 == rc2 {
        return 0;
    }
    let truthy = |s: Option<&str>| s.is_some_and(|s| !s.is_empty());
    if !truthy(rc1) {
        return i32::from(truthy(rc2));
    }
    if !truthy(rc2) {
        return -1;
    }
    nat_cmp(rc1, rc2)
}

// ------------------------------------------------------------------ bumping

/// `Version._increment_prerelease` with `_LAST_PRERELEASE = ^(.*\.)?(\d+)$` (`re.search`,
/// Unicode `\d`, `.` excludes `\n`, `$` also matches before a final `\n`).
#[must_use]
pub fn increment_prerelease(s: &str) -> String {
    let body = s.strip_suffix('\n').unwrap_or(s);
    let matched = (|| {
        if body.contains('\n') {
            return None; // `.` and `\d` cannot match `\n`, and `^` only matches at 0
        }
        let chars: Vec<char> = body.chars().collect();
        let digits = chars
            .iter()
            .rev()
            .take_while(|c| decimal(**c).is_some())
            .count();
        if digits == 0 {
            return None;
        }
        let head = &chars[..chars.len() - digits];
        if !head.is_empty() && head.last() != Some(&'.') {
            return None;
        }
        let group1: String = head.iter().collect();
        let group2: String = chars[chars.len() - digits..].iter().collect();
        Some((group1, group2))
    })();
    match matched {
        Some((g1, g2)) => {
            let next = increment_decimal(&g2);
            if g1.is_empty() { next } else { g1 + &next }
        }
        None => format!("{s}.0"),
    }
}

/// `Version._increment_string`: increments the last run of Unicode digits, keeping the
/// original's slice arithmetic `s[:max(end - len(next_), start)] + next_ + s[end:]`.
#[must_use]
pub fn increment_string(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut last: Option<(usize, usize)> = None;
    let mut i = 0;
    while i < chars.len() {
        if decimal(chars[i]).is_some() {
            let start = i;
            while i < chars.len() && decimal(chars[i]).is_some() {
                i += 1;
            }
            last = Some((start, i));
        } else {
            i += 1;
        }
    }
    let Some((start, end)) = last else {
        return s.to_owned();
    };
    let run: String = chars[start..end].iter().collect();
    let next = increment_decimal(&run);
    let cut = end.saturating_sub(next.chars().count()).max(start);
    let mut out: String = chars[..cut].iter().collect();
    out.push_str(&next);
    out.extend(&chars[end..]);
    out
}

/// `re.fullmatch(f"{re.escape(token)}(\d+)", prerelease)` from `Version.next_version`:
/// returns the digit group.
#[must_use]
pub fn token_number<'a>(token: &str, prerelease: &'a str) -> Option<&'a str> {
    let rest = prerelease.strip_prefix(token)?;
    is_decimal(rest).then_some(rest)
}

// ------------------------------------------------------------------ match()

/// Comparison operator of a `match()` expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchOp {
    /// `>`
    Gt,
    /// `<`
    Lt,
    /// `==` (also for a bare version)
    Eq,
    /// `!=`
    Ne,
    /// `>=`
    Ge,
    /// `<=`
    Le,
}

impl MatchOp {
    /// Whether a `compare()` result satisfies the operator (`possibilities_dict`).
    #[must_use]
    pub fn accepts(self, cmp: i32) -> bool {
        match self {
            Self::Gt => cmp == 1,
            Self::Lt => cmp == -1,
            Self::Eq => cmp == 0,
            Self::Ne => cmp == -1 || cmp == 1,
            Self::Ge => cmp == 0 || cmp == 1,
            Self::Le => cmp == -1 || cmp == 0,
        }
    }
}

/// Splits a `match()` expression into operator and version (code-point slicing like
/// `match_expr[:2]`). `None` means the original raises `ValueError`.
#[must_use]
pub fn split_match_expr(expr: &str) -> Option<(MatchOp, &str)> {
    let mut it = expr.char_indices();
    let first = it.next().map(|(_, c)| c);
    let second_end = it.next().map_or(expr.len(), |(i, c)| i + c.len_utf8());
    let prefix = &expr[..second_end];
    let op2 = match prefix {
        ">=" => Some(MatchOp::Ge),
        "<=" => Some(MatchOp::Le),
        "==" => Some(MatchOp::Eq),
        "!=" => Some(MatchOp::Ne),
        _ => None,
    };
    if let Some(op) = op2 {
        return Some((op, &expr[2..]));
    }
    match first {
        Some('>') => Some((MatchOp::Gt, &expr[1..])),
        Some('<') => Some((MatchOp::Lt, &expr[1..])),
        Some(c) if c.is_ascii_digit() => Some((MatchOp::Eq, expr)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_digits_like_python() {
        assert_eq!(decimal('\u{0661}'), Some(1)); // ARABIC-INDIC DIGIT ONE
        assert_eq!(decimal('\u{00B2}'), None); // SUPERSCRIPT TWO: isdigit, not isdecimal
        assert_eq!(prerelease_key("\u{0661}\u{0662}").text, "12");
    }

    #[test]
    fn increment_keeps_width_like_original() {
        assert_eq!(increment_string("build.007"), "build.008");
        assert_eq!(increment_string("build.099"), "build.100");
        assert_eq!(increment_string("build.99"), "build.100");
        assert_eq!(increment_prerelease("rc.1\n"), "rc.2"); // `$` before final newline
        assert_eq!(increment_prerelease("a\nb.1"), "a\nb.1.0");
    }
}
