//! Rust port of [hashicorp/go-version] at `5ca63ba`: version parsing,
//! comparison and constraints. Strings are bytes because Go strings need not be
//! UTF-8 and error messages must echo the input exactly.
//!
//! [hashicorp/go-version]: https://github.com/hashicorp/go-version
#![forbid(unsafe_code)]

use humanize::gostrconv::quote;
use regex::bytes::{Captures, Regex};
use std::cmp::Ordering;
use std::sync::OnceLock;

/// The patterns are Go's, character for character.
pub const VERSION_REGEXP_RAW: &str = concat!(
    r"v?([0-9]+(\.[0-9]+)*?)",
    r"(-([0-9]+[0-9A-Za-z\-~]*(\.[0-9A-Za-z\-~]+)*)|(-?([A-Za-z\-~]+[0-9A-Za-z\-~]*(\.[0-9A-Za-z\-~]+)*)))?",
    r"(\+([0-9A-Za-z\-~]+(\.[0-9A-Za-z\-~]+)*))?",
    r"?"
);
pub const SEMVER_REGEXP_RAW: &str = concat!(
    r"v?([0-9]+(\.[0-9]+)*?)",
    r"(-([0-9]+[0-9A-Za-z\-~]*(\.[0-9A-Za-z\-~]+)*)|(-([A-Za-z\-~]+[0-9A-Za-z\-~]*(\.[0-9A-Za-z\-~]+)*)))?",
    r"(\+([0-9A-Za-z\-~]+(\.[0-9A-Za-z\-~]+)*))?",
    r"?"
);

fn version_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(&format!("(?-u)^{VERSION_REGEXP_RAW}$")).expect("valid"))
}
fn semver_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(&format!("(?-u)^{SEMVER_REGEXP_RAW}$")).expect("valid"))
}
fn constraint_re() -> &'static Regex {
    // Go's `\s` is [\t\n\f\r ]. Rust's ASCII `\s` also matches \v, so spell it out.
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        let s = r"[\t\n\x0C\r ]";
        Regex::new(&format!(
            "(?-u)^{s}*(<=|>=|!=|~>|<|>|=|){s}*({VERSION_REGEXP_RAW}){s}*$"
        ))
        .expect("valid")
    })
}

/// `version.Version`. Field names follow the Go struct.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Version {
    pub metadata: Vec<u8>,
    pub pre: Vec<u8>,
    pub segments: Vec<i64>,
    pub si: usize,
    pub original: Vec<u8>,
    pub prefix: Vec<u8>,
}

/// `fmt.Errorf` texts of the Go package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub Vec<u8>);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&String::from_utf8_lossy(&self.0))
    }
}

fn group<'a>(c: &Captures<'a>, i: usize) -> &'a [u8] {
    c.get(i).map_or(&[], |m| m.as_bytes())
}

/// `NewVersion(v)` or `NewVersion(v, WithPrefix(p))` (an empty prefix is no prefix).
pub fn new_version(v: &[u8], prefix: &[u8]) -> Result<Version, Error> {
    let mut to_parse = v;
    if !prefix.is_empty() {
        match v.strip_prefix(prefix) {
            Some(rest) => to_parse = rest,
            None => {
                return Err(Error(
                    format!(
                        "version {} does not have prefix {}",
                        quote(v),
                        quote(prefix)
                    )
                    .into_bytes(),
                ))
            }
        }
    }
    let mut ver = parse(to_parse, version_re())?;
    ver.prefix = prefix.to_vec();
    ver.original = v.to_vec();
    Ok(ver)
}

/// `NewSemver(v)`.
pub fn new_semver(v: &[u8]) -> Result<Version, Error> {
    parse(v, semver_re())
}

fn parse(v: &[u8], re: &Regex) -> Result<Version, Error> {
    let Some(m) = re.captures(v) else {
        return Err(Error([&b"malformed version: "[..], v].concat()));
    };
    let parts: Vec<&[u8]> = group(&m, 1).split(|&b| b == b'.').collect();
    let mut segments = Vec::with_capacity(parts.len().max(3));
    for p in &parts {
        match humanize::gostrconv::parse_int(p) {
            Ok(n) => segments.push(n),
            Err((_, e)) => return Err(Error(format!("error parsing version: {e}").into_bytes())),
        }
    }
    while segments.len() < 3 {
        segments.push(0);
    }
    let mut pre = group(&m, 7);
    if pre.is_empty() {
        pre = group(&m, 4);
    }
    Ok(Version {
        metadata: group(&m, 10).to_vec(),
        pre: pre.to_vec(),
        segments,
        si: parts.len(),
        original: v.to_vec(),
        prefix: Vec::new(),
    })
}

fn all_zero(s: &[i64]) -> bool {
    s.iter().all(|&x| x == 0)
}

fn is_numeric_identifier(s: &[u8]) -> bool {
    !s.is_empty() && s.iter().all(u8::is_ascii_digit)
}

fn compare_numeric_identifiers(a: &[u8], b: &[u8]) -> i32 {
    if a.len() != b.len() {
        return if a.len() > b.len() { 1 } else { -1 };
    }
    ord(a.cmp(b))
}

fn ord(o: Ordering) -> i32 {
    match o {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

fn compare_part(a: &[u8], b: &[u8]) -> i32 {
    if a == b {
        return 0;
    }
    let an = is_numeric_identifier(a);
    let bn = is_numeric_identifier(b);
    if a.is_empty() {
        return -1;
    }
    if b.is_empty() {
        return 1;
    }
    match (an, bn) {
        (true, false) => -1,
        (false, true) => 1,
        (true, true) => compare_numeric_identifiers(a, b),
        // Go compares strings bytewise, like Rust slices.
        (false, false) => {
            if a > b {
                1
            } else {
                -1
            }
        }
    }
}

fn compare_prereleases(a: &[u8], b: &[u8]) -> i32 {
    if a == b {
        return 0;
    }
    let sa: Vec<&[u8]> = a.split(|&c| c == b'.').collect();
    let sb: Vec<&[u8]> = b.split(|&c| c == b'.').collect();
    for i in 0..sa.len().max(sb.len()) {
        let pa = sa.get(i).copied().unwrap_or(b"");
        let pb = sb.get(i).copied().unwrap_or(b"");
        let c = compare_part(pa, pb);
        if c != 0 {
            return c;
        }
    }
    0
}

impl Version {
    /// `v.String()`
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        let zero = [0i64; 3];
        let segs: &[i64] = if self.segments.is_empty() {
            &zero
        } else {
            &self.segments
        };
        for (i, s) in segs.iter().enumerate() {
            if i > 0 {
                buf.push(b'.');
            }
            use std::io::Write;
            write!(buf, "{s}").expect("writing to a Vec cannot fail");
        }
        if !self.pre.is_empty() {
            buf.push(b'-');
            buf.extend_from_slice(&self.pre);
        }
        if !self.metadata.is_empty() {
            buf.push(b'+');
            buf.extend_from_slice(&self.metadata);
        }
        buf
    }

    /// `v.String() == other.String()` without building the strings when the
    /// fields decide it: parsed versions have non-negative segments and no '+'
    /// in pre/metadata, so the rendering is unambiguous and field equality is
    /// string equality. Anything else falls back to comparing the strings.
    fn same_string(&self, o: &Version) -> bool {
        let segs = |v: &'_ Version| -> Vec<i64> {
            if v.segments.is_empty() {
                vec![0; 3]
            } else {
                v.segments.clone()
            }
        };
        let canonical = |v: &Version| {
            v.segments.iter().all(|&s| s >= 0)
                && !v.pre.contains(&b'+')
                && !v.metadata.contains(&b'+')
        };
        if canonical(self) && canonical(o) {
            let same_segs = if !self.segments.is_empty() && !o.segments.is_empty() {
                self.segments == o.segments
            } else {
                segs(self) == segs(o)
            };
            return same_segs && self.pre == o.pre && self.metadata == o.metadata;
        }
        self.to_bytes() == o.to_bytes()
    }

    fn equal_segments(&self, o: &Version) -> bool {
        self.segments == o.segments
    }

    /// `v.Compare(other)`: -1, 0 or 1.
    pub fn compare(&self, other: &Version) -> i32 {
        if self.same_string(other) {
            return 0;
        }
        if self.equal_segments(other) {
            let (a, b) = (&self.pre, &other.pre);
            return match (a.is_empty(), b.is_empty()) {
                (true, true) => 0,
                (true, false) => 1,
                (false, true) => -1,
                (false, false) => compare_prereleases(a, b),
            };
        }
        let (s, o) = (&self.segments, &other.segments);
        for i in 0..s.len().max(o.len()) {
            if i >= s.len() {
                return if all_zero(&o[i..]) { 0 } else { -1 };
            } else if i >= o.len() {
                return if all_zero(&s[i..]) { 0 } else { 1 };
            }
            match s[i].cmp(&o[i]) {
                Ordering::Equal => continue,
                Ordering::Less => return -1,
                Ordering::Greater => return 1,
            }
        }
        0
    }

    /// `v.Core()`: a new version with only the first three segments.
    pub fn core(&self) -> Version {
        if self.segments.is_empty() {
            return new_version(b"0.0.0", b"").expect("valid");
        }
        let s = &self.segments;
        new_version(format!("{}.{}.{}", s[0], s[1], s[2]).as_bytes(), b"").expect("valid")
    }

    pub fn less_than(&self, o: &Version) -> bool {
        self.compare(o) < 0
    }
}

/// `v.Equal(o)` with Go's nil handling.
pub fn equal(v: Option<&Version>, o: Option<&Version>) -> bool {
    match (v, o) {
        (Some(v), Some(o)) => v.compare(o) == 0,
        (None, None) => true,
        _ => false,
    }
}

/// Go's `operator` runes; the order of these values drives `Constraints.Less`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Equal = '=' as isize,
    NotEqual = '≠' as isize,
    GreaterThan = '>' as isize,
    LessThan = '<' as isize,
    GreaterThanEqual = '≥' as isize,
    LessThanEqual = '≤' as isize,
    Pessimistic = '~' as isize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Constraint {
    pub op: Op,
    pub check: Version,
    pub original: Vec<u8>,
}

/// The regexp step of `parseSingle`: operator and version text.
pub fn split_constraint(v: &[u8]) -> Result<(Op, Vec<u8>), Error> {
    let Some(m) = constraint_re().captures(v) else {
        return Err(Error([&b"malformed constraint: "[..], v].concat()));
    };
    let op = match group(&m, 1) {
        b"!=" => Op::NotEqual,
        b">" => Op::GreaterThan,
        b"<" => Op::LessThan,
        b">=" => Op::GreaterThanEqual,
        b"<=" => Op::LessThanEqual,
        b"~>" => Op::Pessimistic,
        _ => Op::Equal,
    };
    Ok((op, group(&m, 2).to_vec()))
}

/// `parseSingle(v)`.
pub fn parse_single(v: &[u8]) -> Result<Constraint, Error> {
    let (op, text) = split_constraint(v)?;
    let check = new_version(&text, b"")?;
    Ok(Constraint {
        op,
        check,
        original: v.to_vec(),
    })
}

/// `NewConstraint(v)`: comma-separated constraints.
pub fn new_constraint(v: &[u8]) -> Result<Vec<Constraint>, Error> {
    v.split(|&b| b == b',').map(parse_single).collect()
}

fn prerelease_check(v: &Version, c: &Version) -> bool {
    match (!v.pre.is_empty(), !c.pre.is_empty()) {
        (true, true) => v.equal_segments(c),
        (true, false) => false,
        _ => true,
    }
}

impl Constraint {
    /// `c.Check(v)`
    pub fn check(&self, v: &Version) -> bool {
        check_op(self.op, v, &self.check)
    }
}

/// The constraint functions (`constraintEqual`, ...), selected by operator.
pub fn check_op(op: Op, v: &Version, c: &Version) -> bool {
    match op {
        Op::Equal => v.compare(c) == 0,
        Op::NotEqual => v.compare(c) != 0,
        Op::GreaterThan => prerelease_check(v, c) && v.compare(c) == 1,
        Op::LessThan => prerelease_check(v, c) && v.compare(c) == -1,
        Op::GreaterThanEqual => prerelease_check(v, c) && v.compare(c) >= 0,
        Op::LessThanEqual => prerelease_check(v, c) && v.compare(c) <= 0,
        Op::Pessimistic => {
            if !prerelease_check(v, c) || (!c.pre.is_empty() && v.pre.is_empty()) {
                return false;
            }
            if v.less_than(c) {
                return false;
            }
            let cs = c.segments.len();
            if cs > v.segments.len() {
                return false;
            }
            for i in 0..c.si.saturating_sub(1) {
                if v.segments[i] != c.segments[i] {
                    return false;
                }
            }
            c.segments[cs - 1] <= v.segments[cs - 1]
        }
    }
}

/// `Constraints.Check(v)`: all must hold.
pub fn check_all(cs: &[Constraint], v: &Version) -> bool {
    cs.iter().all(|c| c.check(v))
}

/// `Constraints.Less(i, j)`.
pub fn constraint_less(a: &Constraint, b: &Constraint) -> bool {
    let (x, y) = (a.op as isize, b.op as isize);
    x < y || (x == y && a.check.less_than(&b.check))
}

/// `sort.Stable(Constraints)`.
///
/// `Compare` is not transitive ("1.0.0.0-beta" equals both "1.0.0-beta" and
/// "1.0.0", which differ), so the result depends on which pairs the algorithm
/// compares. Rust's `sort_by` would pick other pairs; Go's insertion-sort plus
/// SymMerge is ported as is.
pub fn sort_constraints(cs: &mut [Constraint]) {
    go_stable(cs, constraint_less);
}

/// `Constraints.Equals(c)`: same operators and versions after a stable sort.
pub fn constraints_equals(a: &[Constraint], b: &[Constraint]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut l = a.to_vec();
    let mut r = b.to_vec();
    sort_constraints(&mut l);
    sort_constraints(&mut r);
    l.iter()
        .zip(&r)
        .all(|(x, y)| x.op == y.op && equal(Some(&x.check), Some(&y.check)))
}

/// Go's `sort.Stable`: insertion sort on blocks of 20, then SymMerge passes.
pub fn go_stable<T>(data: &mut [T], less: impl Fn(&T, &T) -> bool) {
    let n = data.len();
    let mut block = 20;
    let (mut a, mut b) = (0, block);
    while b <= n {
        insertion_sort(data, a, b, &less);
        a = b;
        b += block;
    }
    insertion_sort(data, a, n, &less);
    while block < n {
        a = 0;
        b = 2 * block;
        while b <= n {
            sym_merge(data, a, a + block, b, &less);
            a = b;
            b += 2 * block;
        }
        let m = a + block;
        if m < n {
            sym_merge(data, a, m, n, &less);
        }
        block *= 2;
    }
}

fn insertion_sort<T>(d: &mut [T], a: usize, b: usize, less: &impl Fn(&T, &T) -> bool) {
    for i in a + 1..b {
        let mut j = i;
        while j > a && less(&d[j], &d[j - 1]) {
            d.swap(j, j - 1);
            j -= 1;
        }
    }
}

fn sym_merge<T>(d: &mut [T], a: usize, m: usize, b: usize, less: &impl Fn(&T, &T) -> bool) {
    if m - a == 1 {
        let (mut i, mut j) = (m, b);
        while i < j {
            let h = (i + j) / 2;
            if less(&d[h], &d[a]) {
                i = h + 1;
            } else {
                j = h;
            }
        }
        for k in a..i.saturating_sub(1) {
            d.swap(k, k + 1);
        }
        return;
    }
    if b - m == 1 {
        let (mut i, mut j) = (a, m);
        while i < j {
            let h = (i + j) / 2;
            if !less(&d[m], &d[h]) {
                i = h + 1;
            } else {
                j = h;
            }
        }
        let mut k = m;
        while k > i {
            d.swap(k, k - 1);
            k -= 1;
        }
        return;
    }
    let mid = (a + b) / 2;
    let n = mid + m;
    let (mut start, mut r) = if m > mid { (n - b, mid) } else { (a, m) };
    let p = n - 1;
    while start < r {
        let c = (start + r) / 2;
        if !less(&d[p - c], &d[c]) {
            start = c + 1;
        } else {
            r = c;
        }
    }
    let end = n - start;
    if start < m && m < end {
        rotate(d, start, m, end);
    }
    if a < start && start < mid {
        sym_merge(d, a, start, mid, less);
    }
    if mid < end && end < b {
        sym_merge(d, mid, end, b, less);
    }
}

fn rotate<T>(d: &mut [T], a: usize, m: usize, b: usize) {
    let (mut i, mut j) = (m - a, b - m);
    while i != j {
        if i > j {
            swap_range(d, m - i, m, j);
            i -= j;
        } else {
            swap_range(d, m - i, m + j - i, i);
            j -= i;
        }
    }
    swap_range(d, m - i, m, i);
}

fn swap_range<T>(d: &mut [T], a: usize, b: usize, n: usize) {
    for i in 0..n {
        d.swap(a + i, b + i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basics() {
        let v = new_version(b"1.2.3-beta+meta", b"").unwrap();
        assert_eq!(v.to_bytes(), b"1.2.3-beta+meta");
        assert_eq!(new_version(b"1.2", b"").unwrap().si, 2);
        let a = new_version(b"1.0.0-alpha.1", b"").unwrap();
        let b = new_version(b"1.0.0-alpha.beta", b"").unwrap();
        assert_eq!(a.compare(&b), -1);
        let c = new_constraint(b">= 1.0, < 1.4").unwrap();
        assert!(check_all(&c, &new_version(b"1.2", b"").unwrap()));
        assert!(new_version(b"1.2", b"x")
            .unwrap_err()
            .to_string()
            .contains("does not have prefix"));
    }
}
