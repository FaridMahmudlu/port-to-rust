//! Port of [camelcase](https://github.com/sindresorhus/camelcase).
//!
//! Strings are sequences of code points as JavaScript iterates them (`[...s]`,
//! and the `v`-flag regexes): a well-formed surrogate pair is one astral code
//! point, a lone surrogate is a code point of its own. Lengths that the
//! JavaScript reads with `.length` are counted in UTF-16 units.
//!
//! Unicode properties and case mappings come from `tables.rs`, generated from
//! V8 (`harness/gen_tables.mjs`), so the port follows the engine's Unicode
//! version. Only root (locale-independent) casing is ported; the binding sends
//! Turkish, Azeri, Lithuanian and Greek locales to the original JavaScript.

#[allow(clippy::unreadable_literal)]
mod tables;
use tables::*;

fn in_ranges(c: u32, t: &[(u32, u32)]) -> bool {
    t.binary_search_by(|&(lo, hi)| {
        if hi < c {
            std::cmp::Ordering::Less
        } else if lo > c {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    })
    .is_ok()
}

// Each property has an ASCII fast path; the tables answer the rest.
fn ascii(c: u32) -> Option<u8> {
    u8::try_from(c).ok().filter(u8::is_ascii)
}
fn is_upper_letter(c: u32) -> bool {
    match ascii(c) {
        Some(b) => b.is_ascii_uppercase(),
        None => in_ranges(c, &UPPERCASE_LETTER),
    }
}
fn is_lower_letter(c: u32) -> bool {
    match ascii(c) {
        Some(b) => b.is_ascii_lowercase(),
        None => in_ranges(c, &LOWERCASE_LETTER),
    }
}
fn is_alphabetic(c: u32) -> bool {
    match ascii(c) {
        Some(b) => b.is_ascii_alphabetic(),
        None => in_ranges(c, &ALPHABETIC),
    }
}
fn is_digit(c: u32) -> bool {
    match ascii(c) {
        Some(b) => b.is_ascii_digit(),
        None => in_ranges(c, &DECIMAL_NUMBER),
    }
}
/// `[\p{Alphabetic}\p{Number}_]`
fn is_ident(c: u32) -> bool {
    match ascii(c) {
        Some(b) => b.is_ascii_alphanumeric() || b == b'_',
        None => is_alphabetic(c) || in_ranges(c, &NUMBER),
    }
}
/// `[ \-._]`
fn is_sep(c: u32) -> bool {
    matches!(c, 0x20 | 0x2d | 0x2e | 0x5f)
}

fn map_one(c: u32, table: &[(u32, [u32; 3])], out: &mut Vec<u32>) {
    if let Some(b) = ascii(c) {
        let is_lower_table = std::ptr::eq(table.as_ptr(), LOWER.as_ptr());
        out.push(u32::from(if is_lower_table {
            b.to_ascii_lowercase()
        } else {
            b.to_ascii_uppercase()
        }));
        return;
    }
    match table.binary_search_by_key(&c, |&(k, _)| k) {
        Ok(i) => out.extend(table[i].1.iter().copied().filter(|&x| x != 0)),
        Err(_) => out.push(c),
    }
}

/// `String.fromCodePoint(c).toLowerCase()` as code points.
fn lower_char(c: u32) -> Vec<u32> {
    let mut v = Vec::with_capacity(1);
    map_one(c, &LOWER, &mut v);
    v
}

/// `String.fromCodePoint(c).toUpperCase()` as code points.
fn upper_char(c: u32) -> Vec<u32> {
    let mut v = Vec::with_capacity(1);
    map_one(c, &UPPER, &mut v);
    v
}

fn upper(s: &[u32]) -> Vec<u32> {
    let mut v = Vec::with_capacity(s.len());
    for &c in s {
        map_one(c, &UPPER, &mut v);
    }
    v
}

const CAPITAL_SIGMA: u32 = 0x3a3;

/// `s.toLowerCase()` on a whole string: per-character mappings, plus the one
/// context-dependent rule of root casing, Final_Sigma.
fn lower(s: &[u32]) -> Vec<u32> {
    let mut v = Vec::with_capacity(s.len());
    for (i, &c) in s.iter().enumerate() {
        if c == CAPITAL_SIGMA {
            let cased = |c: u32| in_ranges(c, &CASED);
            let ignorable = |c: u32| in_ranges(c, &CASE_IGNORABLE);
            let before = s[..i]
                .iter()
                .rev()
                .find(|&&c| !ignorable(c))
                .is_some_and(|&c| cased(c));
            let after = s[i + 1..]
                .iter()
                .find(|&&c| !ignorable(c))
                .is_some_and(|&c| cased(c));
            v.push(if before && !after { 0x3c2 } else { 0x3c3 });
        } else {
            map_one(c, &LOWER, &mut v);
        }
    }
    v
}

/// UTF-16 length, as `.length` sees it.
fn utf16_len(s: &[u32]) -> usize {
    s.iter().map(|&c| if c > 0xffff { 2 } else { 1 }).sum()
}

/// ECMAScript WhiteSpace and LineTerminator (what `trim()` removes).
fn is_js_space(c: u32) -> bool {
    matches!(c, 0x09..=0x0d | 0x20 | 0xa0 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029
        | 0x202f | 0x205f | 0x3000 | 0xfeff)
}

fn trim(s: &[u32]) -> &[u32] {
    let a = s.iter().position(|&c| !is_js_space(c)).unwrap_or(s.len());
    let b = s
        .iter()
        .rposition(|&c| !is_js_space(c))
        .map_or(a, |p| p + 1);
    &s[a..b]
}

/// Options after the binding has read them: truthiness only.
#[derive(Clone, Copy, Default)]
pub struct Options {
    pub pascal_case: bool,
    pub preserve_consecutive_uppercase: bool,
    pub capitalize_after_number: bool,
}

fn preserve_camel_case(input: &[u32], preserve_consecutive_uppercase: bool) -> Vec<u32> {
    const DASH: u32 = 0x2d;
    let mut chars = input.to_vec();
    let mut is_last_char_lower = false;
    let mut is_last_char_upper = false;
    let mut is_last_last_char_upper = false;
    let mut index = 0;
    while index < chars.len() {
        let character = chars[index];
        let is_last_last_char_preserved = if index > 2 {
            chars[index - 3] == DASH
        } else {
            true
        };
        if is_last_char_lower && is_upper_letter(character) {
            chars.insert(index, DASH);
            is_last_char_lower = false;
            is_last_last_char_upper = is_last_char_upper;
            is_last_char_upper = true;
            index += 1;
        } else if is_last_char_upper
            && is_last_last_char_upper
            && is_lower_letter(character)
            && (!is_last_last_char_preserved || preserve_consecutive_uppercase)
        {
            // Inserted before the previous character: this one is looked at
            // again on the next turn, as in the JavaScript.
            chars.insert(index - 1, DASH);
            is_last_last_char_upper = is_last_char_upper;
            is_last_char_upper = false;
            is_last_char_lower = true;
        } else {
            let lo = lower_char(character);
            let up = upper_char(character);
            let same_lo = lo.as_slice() == [character];
            let same_up = up.as_slice() == [character];
            is_last_char_lower = same_lo && !same_up;
            is_last_last_char_upper = is_last_char_upper;
            is_last_char_upper = same_up && !same_lo;
        }
        index += 1;
    }
    chars
}

fn process_with_case_preservation(input: &[u32], preserve: bool) -> Vec<u32> {
    let mut result = Vec::with_capacity(input.len());
    let mut was_number_before = false;
    for (index, &character) in input.iter().enumerate() {
        let is_upper = is_upper_letter(character);
        let is_lone_leading_capital = index == 0
            && is_upper
            && !(index + 1 < input.len() && is_upper_letter(input[index + 1]));
        if was_number_before && is_alphabetic(character) {
            result.push(character);
            was_number_before = false;
        } else if preserve && is_upper && !is_lone_leading_capital {
            result.push(character);
        } else if is_digit(character) {
            result.push(character);
            was_number_before = true;
        } else if is_sep(character) {
            result.push(character);
            was_number_before = false;
        } else {
            result.extend(lower_char(character));
            was_number_before = false;
        }
    }
    result
}

/// `replaceAll(/\p{Decimal_Number}+(?<identifier>[\p{Alphabetic}\p{Number}_]|$)/gv, ...)`
fn numbers_and_identifier(s: &[u32]) -> Vec<u32> {
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if !is_digit(s[i]) {
            out.push(s[i]);
            i += 1;
            continue;
        }
        let run = s[i..].iter().take_while(|&&c| is_digit(c)).count();
        // Greedy, then backtrack one digit at a time.
        let mut matched = None;
        for k in (1..=run).rev() {
            let j = i + k;
            if j == s.len() {
                matched = Some((j, None));
                break;
            }
            if is_ident(s[j]) {
                matched = Some((j + 1, Some(j)));
                break;
            }
        }
        let Some((end, ident)) = matched else {
            out.push(s[i]);
            i += 1;
            continue;
        };
        // `string.charAt(offset + match.length)`
        let next_is_sep = end < s.len() && is_sep(s[end]);
        match ident {
            Some(j) if !next_is_sep => {
                out.extend_from_slice(&s[i..j]);
                out.extend(upper_char(s[j]));
            }
            _ => out.extend_from_slice(&s[i..end]),
        }
        i = end;
    }
    out
}

/// `replaceAll(/[ \-._]+(?<identifier>[\p{Alphabetic}\p{Number}_]|$)/gv, (_, id) => toUpperCase(id))`
fn separators_and_identifier(s: &[u32]) -> Vec<u32> {
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if !is_sep(s[i]) {
            out.push(s[i]);
            i += 1;
            continue;
        }
        let run = s[i..].iter().take_while(|&&c| is_sep(c)).count();
        let mut matched = None;
        for k in (1..=run).rev() {
            let j = i + k;
            if j == s.len() {
                matched = Some((j, None));
                break;
            }
            if is_ident(s[j]) {
                matched = Some((j + 1, Some(s[j])));
                break;
            }
        }
        match matched {
            Some((end, ident)) => {
                if let Some(c) = ident {
                    out.extend(upper_char(c));
                }
                i = end;
            }
            None => {
                out.push(s[i]);
                i += 1;
            }
        }
    }
    out
}

/// `camelCase(input)` for a string input, root casing.
pub fn camel_case(input: &[u32], o: Options) -> Vec<u32> {
    camel_case_trimmed(trim(input), o)
}

/// `camelCase([...])`: each element trimmed, empty ones dropped, joined by `-`.
pub fn camel_case_array(elements: &[Vec<u32>], o: Options) -> Vec<u32> {
    let mut joined = Vec::new();
    for e in elements.iter().map(|e| trim(e)).filter(|e| !e.is_empty()) {
        if !joined.is_empty() {
            joined.push(0x2d);
        }
        joined.extend_from_slice(e);
    }
    camel_case_trimmed(&joined, o)
}

fn camel_case_trimmed(input: &[u32], o: Options) -> Vec<u32> {
    if input.is_empty() {
        return Vec::new();
    }
    // /^[$_]*/
    let plen = input
        .iter()
        .take_while(|&&c| c == 0x24 || c == 0x5f)
        .count();
    let (prefix, input) = input.split_at(plen);
    let mut result = prefix.to_vec();
    if input.is_empty() {
        return result;
    }
    if utf16_len(input) == 1 {
        if is_sep(input[0]) {
            return result;
        }
        result.extend(if o.pascal_case {
            upper(input)
        } else {
            lower(input)
        });
        return result;
    }
    let mut input = input.to_vec();
    if input != lower(&input) {
        input = preserve_camel_case(&input, o.preserve_consecutive_uppercase);
    }
    let lead = input.iter().take_while(|&&c| is_sep(c)).count();
    input.drain(..lead);
    input = if o.capitalize_after_number {
        if o.preserve_consecutive_uppercase {
            // input.replace(/^\p{Lu}(?!\p{Lu})/v, toLowerCase)
            if !input.is_empty()
                && is_upper_letter(input[0])
                && !input.get(1).is_some_and(|&c| is_upper_letter(c))
            {
                let mut v = lower_char(input[0]);
                v.extend_from_slice(&input[1..]);
                v
            } else {
                input
            }
        } else {
            lower(&input)
        }
    } else {
        process_with_case_preservation(&input, o.preserve_consecutive_uppercase)
    };
    if o.pascal_case && !input.is_empty() {
        let mut v = upper_char(input[0]);
        v.extend_from_slice(&input[1..]);
        input = v;
    }
    let with_numbers = if o.capitalize_after_number {
        numbers_and_identifier(&input)
    } else {
        input
    };
    result.extend(separators_and_identifier(&with_numbers));
    result
}

/// UTF-16 to code points the way `[...s]` splits it.
pub fn from_utf16(s: &[u16]) -> Vec<u32> {
    char::decode_utf16(s.iter().copied())
        .map(|r| r.map_or_else(|e| u32::from(e.unpaired_surrogate()), u32::from))
        .collect()
}

/// Code points back to UTF-16 (lone surrogates as themselves).
pub fn to_utf16(s: &[u32]) -> Vec<u16> {
    let mut out = Vec::with_capacity(s.len());
    for &c in s {
        match char::from_u32(c) {
            Some(ch) => {
                let mut buf = [0u16; 2];
                out.extend_from_slice(ch.encode_utf16(&mut buf));
            }
            None => out.push(c as u16),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cc(s: &str, o: Options) -> String {
        let v = camel_case(&s.chars().map(u32::from).collect::<Vec<_>>(), o);
        v.iter()
            .map(|&c| char::from_u32(c).unwrap_or('?'))
            .collect()
    }

    #[test]
    fn readme_examples() {
        let d = Options {
            capitalize_after_number: true,
            ..Options::default()
        };
        assert_eq!(cc("foo-bar", d), "fooBar");
        assert_eq!(cc("foo_bar", d), "fooBar");
        assert_eq!(cc("Foo-Bar", d), "fooBar");
        assert_eq!(
            cc(
                "Foo-Bar",
                Options {
                    pascal_case: true,
                    ..d
                }
            ),
            "FooBar"
        );
        assert_eq!(cc("--foo.bar", d), "fooBar");
        assert_eq!(
            cc(
                "Foo BAR",
                Options {
                    preserve_consecutive_uppercase: true,
                    ..d
                }
            ),
            "fooBAR"
        );
        assert_eq!(cc("b2b_registration", d), "b2bRegistration");
        assert_eq!(cc("  ", d), "");
        assert_eq!(cc("__foo__bar", d), "__fooBar");
    }
}
