//! Port of [markupsafe](https://github.com/pallets/markupsafe)'s string core:
//! `_escape_inner` (the seam upstream's C `_speedups` fills) and the scanning
//! half of `Markup.striptags`.
//!
//! Text is code units of a Python string (`u8`, `u16` or `u32` by the string's
//! storage kind), so lone surrogates pass through untouched.

/// A Python string code unit.
pub trait Unit: Copy + Into<u32> + TryFrom<u32> {}
impl Unit for u8 {}
impl Unit for u16 {}
impl Unit for u32 {}

fn replacement(c: u32) -> Option<&'static [u8]> {
    Some(match c {
        0x22 => b"&#34;",
        0x27 => b"&#39;",
        0x26 => b"&amp;",
        0x3c => b"&lt;",
        0x3e => b"&gt;",
        _ => return None,
    })
}

/// Extra length escaping adds; 0 means `s` is returned unchanged.
pub fn escape_delta<T: Unit>(s: &[T]) -> usize {
    s.iter()
        .map(|&c| replacement(c.into()).map_or(0, |r| r.len() - 1))
        .sum()
}

/// Escape `s` into `out`, which must hold exactly `s.len() + escape_delta(s)`.
pub fn escape_into<T: Unit>(s: &[T], out: &mut [T]) {
    let mut o = 0;
    let mut run = 0;
    for (i, &c) in s.iter().enumerate() {
        if let Some(r) = replacement(c.into()) {
            out[o..o + (i - run)].copy_from_slice(&s[run..i]);
            o += i - run;
            for &b in r {
                // ASCII always fits a code unit.
                out[o] = T::try_from(u32::from(b)).ok().unwrap_or(c);
                o += 1;
            }
            run = i + 1;
        }
    }
    out[o..].copy_from_slice(&s[run..]);
}

/// Escape to a new vector (tests and the bench).
pub fn escape<T: Unit + Default>(s: &[T]) -> Vec<T> {
    let mut out = vec![T::default(); s.len() + escape_delta(s)];
    escape_into(s, &mut out);
    out
}

/// Python's `str.isspace()` / `str.split()` whitespace: Unicode White_Space
/// plus the information separators U+001C..U+001F (bidi class B/S). This is
/// not `char::is_whitespace`, which leaves those four out.
pub fn is_py_space(c: u32) -> bool {
    matches!(c, 0x09..=0x0d | 0x1c..=0x20 | 0x85 | 0xa0 | 0x1680 | 0x2000..=0x200a
        | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000)
}

fn find<T: Unit>(s: &[T], from: usize, pat: &[u8]) -> Option<usize> {
    if from > s.len() {
        return None;
    }
    s[from..]
        .windows(pat.len())
        .position(|w| w.iter().zip(pat).all(|(&a, &b)| a.into() == u32::from(b)))
        .map(|p| p + from)
}

/// `Markup.striptags` before its final `unescape()`: drop `<...>` tags and
/// `<!--...-->` comments (stopping at the first unclosed one), then collapse
/// whitespace runs to single spaces and trim (`" ".join(value.split())`).
pub fn strip_and_collapse<T: Unit>(value: &[T]) -> Vec<T> {
    let mut kept: Vec<T> = Vec::with_capacity(value.len());
    let mut pos = 0;
    while let Some(start) = find(value, pos, b"<") {
        let end = if find(value, start, b"<!--") == Some(start) {
            match find(value, start + 4, b"-->") {
                Some(e) => e + 3,
                None => break,
            }
        } else {
            match find(value, start, b">") {
                Some(e) => e + 1,
                None => break,
            }
        };
        kept.extend_from_slice(&value[pos..start]);
        pos = end;
    }
    // Python only rebuilds when a tag was found (pos > 0); either way the
    // text from `pos` on is kept.
    kept.extend_from_slice(&value[pos..]);
    let mut out = Vec::with_capacity(kept.len());
    for word in kept
        .split(|&c| is_py_space(c.into()))
        .filter(|w| !w.is_empty())
    {
        if !out.is_empty() {
            if let Ok(sp) = T::try_from(0x20) {
                out.push(sp);
            }
        }
        out.extend_from_slice(word);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> Vec<u32> {
        v.chars().map(u32::from).collect()
    }
    fn back(v: &[u32]) -> String {
        v.iter()
            .map(|&c| char::from_u32(c).unwrap_or('?'))
            .collect()
    }

    #[test]
    fn escapes() {
        assert_eq!(
            back(&escape(&s("<a href=\"x\">'&'</a>"))),
            "&lt;a href=&#34;x&#34;&gt;&#39;&amp;&#39;&lt;/a&gt;"
        );
        assert_eq!(escape_delta(&s("plain")), 0);
    }

    #[test]
    fn strips() {
        assert_eq!(
            back(&strip_and_collapse(&s(
                "  Main &raquo;\t<em>About</em> <!-- x --> y"
            ))),
            "Main &raquo; About y"
        );
        assert_eq!(back(&strip_and_collapse(&s("a <b c"))), "a <b c");
        assert_eq!(back(&strip_and_collapse(&s("a\u{1c}b"))), "a b");
    }
}
