//! Port of the checked API of [utfcpp](https://github.com/nemtrif/utfcpp)
//! (`core.h` and `checked.h`): UTF-8/16/32 validation, decoding and conversion.
//!
//! The C++ functions take iterator pairs; here they take slices and a position.
//! Errors are the C++ exceptions as values, and anything the C++ code has
//! written or moved before throwing stays written or moved here too: partial
//! output, and the iterator position `prior` leaves behind.
//!
//! utfcpp has two UTF-8 decoders, and they disagree on purpose:
//! `validate_next` (used by `find_invalid`, `is_valid`, `replace_invalid`)
//! checks overlong 2-byte leads before reading the trail byte, while
//! `decode_next` (used by `next`, `prior`, `distance`, `utf8to16/32`) reads the
//! trail bytes first. So `"\xC0"` is an overlong sequence to one and "not
//! enough room" to the other. Both are ported as they are.

/// The exceptions of `checked.h`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// `invalid_code_point(cp)`.
    InvalidCodePoint(u32),
    /// `invalid_utf8(octet)`.
    InvalidUtf8(u8),
    /// `invalid_utf16(word)`.
    InvalidUtf16(u16),
    /// `not_enough_room`.
    NotEnoughRoom,
}

/// `internal::utf_error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Utf {
    Ok,
    NotEnoughRoom,
    InvalidLead,
    IncompleteSequence,
    OverlongSequence,
    InvalidCodePoint,
}

const LEAD_SURROGATE_MIN: u32 = 0xd800;
const LEAD_SURROGATE_MAX: u32 = 0xdbff;
const TRAIL_SURROGATE_MIN: u32 = 0xdc00;
const TRAIL_SURROGATE_MAX: u32 = 0xdfff;
const LEAD_OFFSET: u32 = 0xd7c0;
const SURROGATE_OFFSET: u32 = 0xfca0_2400;
const CODE_POINT_MAX: u32 = 0x0010_ffff;

/// The UTF-8 byte order mark.
pub const BOM: [u8; 3] = [0xef, 0xbb, 0xbf];

fn is_trail(b: u8) -> bool {
    b >> 6 == 0x2
}
fn is_lead_surrogate(cp: u32) -> bool {
    (LEAD_SURROGATE_MIN..=LEAD_SURROGATE_MAX).contains(&cp)
}
fn is_trail_surrogate(cp: u32) -> bool {
    (TRAIL_SURROGATE_MIN..=TRAIL_SURROGATE_MAX).contains(&cp)
}
fn is_surrogate(cp: u32) -> bool {
    (LEAD_SURROGATE_MIN..=TRAIL_SURROGATE_MAX).contains(&cp)
}
/// `internal::is_code_point_valid`.
pub fn is_code_point_valid(cp: u32) -> bool {
    cp <= CODE_POINT_MAX && !is_surrogate(cp)
}

fn sequence_length(lead: u8) -> usize {
    if lead < 0x80 {
        1
    } else if lead >> 5 == 0x6 {
        2
    } else if lead >> 4 == 0xe {
        3
    } else if lead >> 3 == 0x1e {
        4
    } else {
        0
    }
}

/// `internal::decode_next`: on error `*it` is unchanged and the code point is 0.
fn decode_next(s: &[u8], it: &mut usize) -> (Utf, u32) {
    let end = s.len();
    if *it == end {
        return (Utf::NotEnoughRoom, 0);
    }
    let lead = s[*it];
    let mut i = *it;
    // `increase_safely`
    let step = |i: &mut usize| -> Result<u8, Utf> {
        *i += 1;
        if *i == end {
            return Err(Utf::NotEnoughRoom);
        }
        if !is_trail(s[*i]) {
            return Err(Utf::IncompleteSequence);
        }
        Ok(s[*i])
    };
    let r: Result<u32, Utf> = (|| match sequence_length(lead) {
        0 => Err(Utf::InvalidLead),
        1 => Ok(u32::from(lead)),
        2 => {
            let t1 = step(&mut i)?;
            let cp = ((u32::from(lead) << 6) & 0x7ff) + u32::from(t1 & 0x3f);
            if lead == 0xc0 || lead == 0xc1 {
                return Err(Utf::OverlongSequence);
            }
            Ok(cp)
        }
        3 => {
            let t1 = step(&mut i)?;
            let t2 = step(&mut i)?;
            let cp = ((u32::from(lead) << 12) & 0xffff)
                + ((u32::from(t1) << 6) & 0xfff)
                + u32::from(t2 & 0x3f);
            if lead == 0xe0 && t1 < 0xa0 {
                return Err(Utf::OverlongSequence);
            }
            if lead == 0xed && t1 > 0x9f {
                return Err(Utf::InvalidCodePoint);
            }
            Ok(cp)
        }
        _ => {
            let t1 = step(&mut i)?;
            let t2 = step(&mut i)?;
            let t3 = step(&mut i)?;
            let cp = ((u32::from(lead) << 18) & 0x1f_ffff)
                + ((u32::from(t1) << 12) & 0x3_ffff)
                + ((u32::from(t2) << 6) & 0xfff)
                + u32::from(t3 & 0x3f);
            if lead == 0xf0 && t1 < 0x90 {
                return Err(Utf::OverlongSequence);
            }
            if lead == 0xf4 && t1 > 0x8f {
                return Err(Utf::InvalidCodePoint);
            }
            if lead >= 0xf5 {
                return Err(Utf::InvalidCodePoint);
            }
            Ok(cp)
        }
    })();
    match r {
        Ok(cp) => {
            *it = i + 1;
            (Utf::Ok, cp)
        }
        // The iterator goes back to the lead and the code point is reset to 0,
        // which is what `invalid_code_point` then reports.
        Err(e) => (e, 0),
    }
}

/// `internal::validate_next`: on error `*it` is unchanged.
fn validate_next(s: &[u8], it: &mut usize) -> Utf {
    let end = s.len();
    if *it == end {
        return Utf::NotEnoughRoom;
    }
    let lead = s[*it];
    let need = |i: usize| -> Result<u8, Utf> {
        if i == end {
            Err(Utf::NotEnoughRoom)
        } else if s[i] & 0xc0 != 0x80 {
            Err(Utf::IncompleteSequence)
        } else {
            Ok(s[i])
        }
    };
    let r: Result<usize, Utf> = (|| {
        if lead < 0x80 {
            Ok(1)
        } else if lead & 0xe0 == 0xc0 {
            if lead == 0xc0 || lead == 0xc1 {
                return Err(Utf::OverlongSequence); // before looking at the trail
            }
            need(*it + 1)?;
            Ok(2)
        } else if lead & 0xf0 == 0xe0 {
            let t1 = need(*it + 1)?;
            need(*it + 2)?;
            if lead == 0xe0 && t1 < 0xa0 {
                return Err(Utf::OverlongSequence);
            }
            if lead == 0xed && t1 > 0x9f {
                return Err(Utf::InvalidCodePoint);
            }
            Ok(3)
        } else if lead & 0xf8 == 0xf0 {
            let t1 = need(*it + 1)?;
            need(*it + 2)?;
            need(*it + 3)?;
            if lead == 0xf0 && t1 < 0x90 {
                return Err(Utf::OverlongSequence);
            }
            if lead == 0xf4 && t1 > 0x8f {
                return Err(Utf::InvalidCodePoint);
            }
            if lead >= 0xf5 {
                return Err(Utf::InvalidCodePoint);
            }
            Ok(4)
        } else {
            Err(Utf::InvalidLead)
        }
    })();
    match r {
        Ok(n) => {
            *it += n;
            Utf::Ok
        }
        Err(e) => e,
    }
}

/// `internal::validate_next16`: on error `*it` is unchanged.
fn validate_next16(s: &[u16], it: &mut usize) -> (Utf, u32) {
    let end = s.len();
    if *it == end {
        return (Utf::NotEnoughRoom, 0);
    }
    let first = u32::from(s[*it]);
    if !is_surrogate(first) {
        *it += 1;
        return (Utf::Ok, first);
    }
    if !is_lead_surrogate(first) {
        return (Utf::InvalidLead, 0);
    }
    if *it + 1 == end {
        return (Utf::NotEnoughRoom, 0);
    }
    let second = u32::from(s[*it + 1]);
    if is_trail_surrogate(second) {
        *it += 2;
        return (
            Utf::Ok,
            (first << 10)
                .wrapping_add(second)
                .wrapping_add(SURROGATE_OFFSET),
        );
    }
    (Utf::IncompleteSequence, 0)
}

fn append_unchecked(cp: u32, out: &mut Vec<u8>) {
    // Truncating casts, as the C++ `static_cast<octet_type>`.
    if cp < 0x80 {
        out.push(cp as u8);
    } else if cp < 0x800 {
        out.extend_from_slice(&[((cp >> 6) | 0xc0) as u8, ((cp & 0x3f) | 0x80) as u8]);
    } else if cp < 0x10000 {
        out.extend_from_slice(&[
            ((cp >> 12) | 0xe0) as u8,
            (((cp >> 6) & 0x3f) | 0x80) as u8,
            ((cp & 0x3f) | 0x80) as u8,
        ]);
    } else {
        out.extend_from_slice(&[
            ((cp >> 18) | 0xf0) as u8,
            (((cp >> 12) & 0x3f) | 0x80) as u8,
            (((cp >> 6) & 0x3f) | 0x80) as u8,
            ((cp & 0x3f) | 0x80) as u8,
        ]);
    }
}

fn append16_unchecked(cp: u32, out: &mut Vec<u16>) {
    if cp < 0x10000 {
        out.push(cp as u16);
    } else {
        out.push((LEAD_OFFSET + (cp >> 10)) as u16);
        out.push((TRAIL_SURROGATE_MIN + (cp & 0x3ff)) as u16);
    }
}

/// `append(cp, out)`.
pub fn append(cp: u32, out: &mut Vec<u8>) -> Result<(), Error> {
    if !is_code_point_valid(cp) {
        return Err(Error::InvalidCodePoint(cp));
    }
    append_unchecked(cp, out);
    Ok(())
}

/// `append16(cp, out)`.
pub fn append16(cp: u32, out: &mut Vec<u16>) -> Result<(), Error> {
    if !is_code_point_valid(cp) {
        return Err(Error::InvalidCodePoint(cp));
    }
    append16_unchecked(cp, out);
    Ok(())
}

/// `find_invalid(start, end)`: offset of the first invalid sequence, or `len`.
pub fn find_invalid(s: &[u8]) -> usize {
    // utfcpp's `validate_next` accepts exactly the well-formed UTF-8 of the
    // Unicode standard (no overlongs, no surrogates, nothing above U+10FFFF),
    // which is what `str::from_utf8` checks, and `valid_up_to` is the start of
    // the first sequence it rejects. The differential test holds this to the
    // byte-by-byte original; `find_invalid_reference` is that original.
    match std::str::from_utf8(s) {
        Ok(_) => s.len(),
        Err(e) => e.valid_up_to(),
    }
}

/// `find_invalid` exactly as utfcpp writes it, kept as the reference.
pub fn find_invalid_reference(s: &[u8]) -> usize {
    let mut it = 0;
    while it != s.len() {
        if validate_next(s, &mut it) != Utf::Ok {
            return it;
        }
    }
    it
}

/// `is_valid(start, end)`.
pub fn is_valid(s: &[u8]) -> bool {
    find_invalid(s) == s.len()
}

/// `find_invalid16(start, end)`.
pub fn find_invalid16(s: &[u16]) -> usize {
    let mut it = 0;
    while it != s.len() {
        if validate_next16(s, &mut it).0 != Utf::Ok {
            return it;
        }
    }
    it
}

/// `is_valid16(start, end)`.
pub fn is_valid16(s: &[u16]) -> bool {
    find_invalid16(s) == s.len()
}

/// `starts_with_bom(it, end)`.
pub fn starts_with_bom(s: &[u8]) -> bool {
    s.starts_with(&BOM)
}

/// `replace_invalid(start, end, out, replacement)`. On error (an invalid
/// replacement code point) `out` keeps what was written before.
pub fn replace_invalid(s: &[u8], replacement: u32, out: &mut Vec<u8>) -> Result<(), Error> {
    let end = s.len();
    let mut start = 0;
    while start != end {
        let seq = start;
        match validate_next(s, &mut start) {
            Utf::Ok => out.extend_from_slice(&s[seq..start]),
            Utf::NotEnoughRoom => {
                append(replacement, out)?;
                start = end;
            }
            Utf::InvalidLead => {
                append(replacement, out)?;
                start += 1;
            }
            Utf::IncompleteSequence | Utf::OverlongSequence | Utf::InvalidCodePoint => {
                append(replacement, out)?;
                start += 1;
                while start != end && is_trail(s[start]) {
                    start += 1;
                }
            }
        }
    }
    Ok(())
}

/// `replace_invalid16(start, end, out, replacement)`.
pub fn replace_invalid16(s: &[u16], replacement: u32, out: &mut Vec<u16>) -> Result<(), Error> {
    let end = s.len();
    let mut start = 0;
    while start != end {
        let seq = start;
        match validate_next16(s, &mut start).0 {
            Utf::Ok => out.extend_from_slice(&s[seq..start]),
            Utf::NotEnoughRoom => {
                append16(replacement, out)?;
                start = end;
            }
            Utf::InvalidLead | Utf::IncompleteSequence => {
                append16(replacement, out)?;
                start += 1;
            }
            _ => {}
        }
    }
    Ok(())
}

/// `next(it, end)` over `s = [.., end)`. On error `*it` is unchanged.
pub fn next(s: &[u8], it: &mut usize) -> Result<u32, Error> {
    match decode_next(s, it) {
        (Utf::Ok, cp) => Ok(cp),
        (Utf::NotEnoughRoom, _) => Err(Error::NotEnoughRoom),
        (Utf::InvalidLead | Utf::IncompleteSequence | Utf::OverlongSequence, _) => {
            Err(Error::InvalidUtf8(s[*it]))
        }
        (Utf::InvalidCodePoint, cp) => Err(Error::InvalidCodePoint(cp)),
    }
}

/// `next16(it, end)`.
pub fn next16(s: &[u16], it: &mut usize) -> Result<u32, Error> {
    match validate_next16(s, it) {
        (Utf::Ok, cp) => Ok(cp),
        (Utf::NotEnoughRoom, _) => Err(Error::NotEnoughRoom),
        _ => Err(Error::InvalidUtf16(s[*it])),
    }
}

/// `prior(it, start)` with `start = 0`. Like the C++, a failure can leave `*it`
/// moved back to where the search for a lead byte stopped.
pub fn prior(s: &[u8], it: &mut usize) -> Result<u32, Error> {
    if *it == 0 {
        return Err(Error::NotEnoughRoom);
    }
    let end = *it;
    loop {
        *it -= 1;
        if !is_trail(s[*it]) {
            break;
        }
        if *it == 0 {
            return Err(Error::InvalidUtf8(s[*it]));
        }
    }
    let mut peek = *it;
    next(&s[..end], &mut peek)
}

/// `prior16(it, start)` with `start = 0`.
pub fn prior16(s: &[u16], it: &mut usize) -> Result<u32, Error> {
    if *it == 0 {
        return Err(Error::NotEnoughRoom);
    }
    let end = *it;
    loop {
        *it -= 1;
        if !is_trail_surrogate(u32::from(s[*it])) {
            break;
        }
        if *it == 0 {
            return Err(Error::InvalidUtf16(s[*it]));
        }
    }
    let mut peek = *it;
    next16(&s[..end], &mut peek)
}

/// `advance(it, n, end)`. For `n >= 0`, `s` ends at `end`; for `n < 0`, `s`
/// starts at `end` (the C++ passes the lower bound in the same parameter).
pub fn advance(s: &[u8], it: &mut usize, n: isize) -> Result<(), Error> {
    if n < 0 {
        for _ in n..0 {
            prior(s, it)?;
        }
    } else {
        for _ in 0..n {
            next(s, it)?;
        }
    }
    Ok(())
}

/// `advance16(it, n, end)`.
pub fn advance16(s: &[u16], it: &mut usize, n: isize) -> Result<(), Error> {
    if n < 0 {
        for _ in n..0 {
            prior16(s, it)?;
        }
    } else {
        for _ in 0..n {
            next16(s, it)?;
        }
    }
    Ok(())
}

/// `distance(first, last)`.
pub fn distance(s: &[u8]) -> Result<isize, Error> {
    let (mut it, mut d) = (0, 0);
    while it < s.len() {
        // Each ASCII byte is one code point.
        while let Some(chunk) = s.get(it..it + 8) {
            if u64::from_ne_bytes(chunk.try_into().expect("8 bytes")) & 0x8080_8080_8080_8080 != 0 {
                break;
            }
            it += 8;
            d += 8;
        }
        if it >= s.len() {
            break;
        }
        next(s, &mut it)?;
        d += 1;
    }
    Ok(d)
}

/// `distance16(first, last)`.
pub fn distance16(s: &[u16]) -> Result<isize, Error> {
    let (mut it, mut d) = (0, 0);
    while it < s.len() {
        next16(s, &mut it)?;
        d += 1;
    }
    Ok(d)
}

/// `utf16to8(start, end, out)`. Output written before an error stays.
pub fn utf16to8(s: &[u16], out: &mut Vec<u8>) -> Result<(), Error> {
    let mut i = 0;
    while i != s.len() {
        let mut cp = u32::from(s[i]);
        i += 1;
        if is_lead_surrogate(cp) {
            if i != s.len() {
                let trail = u32::from(s[i]);
                i += 1;
                if is_trail_surrogate(trail) {
                    cp = (cp << 10)
                        .wrapping_add(trail)
                        .wrapping_add(SURROGATE_OFFSET);
                } else {
                    return Err(Error::InvalidUtf16(trail as u16));
                }
            } else {
                return Err(Error::InvalidUtf16(cp as u16));
            }
        } else if is_trail_surrogate(cp) {
            return Err(Error::InvalidUtf16(cp as u16));
        }
        append(cp, out)?;
    }
    Ok(())
}

/// `utf8to16(start, end, out)`.
pub fn utf8to16(s: &[u8], out: &mut Vec<u16>) -> Result<(), Error> {
    let mut i = 0;
    while i < s.len() {
        let cp = next(s, &mut i)?;
        if cp > 0xffff {
            out.push(((cp >> 10) + LEAD_OFFSET) as u16);
            out.push(((cp & 0x3ff) + TRAIL_SURROGATE_MIN) as u16);
        } else {
            out.push(cp as u16);
        }
    }
    Ok(())
}

/// `utf32to8(start, end, out)`.
pub fn utf32to8(s: &[u32], out: &mut Vec<u8>) -> Result<(), Error> {
    s.iter().try_for_each(|&cp| append(cp, out))
}

/// `utf8to32(start, end, out)`.
pub fn utf8to32(s: &[u8], out: &mut Vec<u32>) -> Result<(), Error> {
    let mut i = 0;
    while i < s.len() {
        out.push(next(s, &mut i)?);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn std_validator_matches_reference() {
        let mut x: u32 = 1;
        for _ in 0..200_000 {
            let mut v = Vec::new();
            for _ in 0..(x % 12) {
                x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
                v.push(match x >> 29 {
                    0..=3 => (x >> 8) as u8,
                    4 => 0x80 | ((x >> 8) as u8 & 0x3f),
                    _ => [0xc2, 0xe0, 0xed, 0xf0, 0xf4, 0x61][(x >> 10) as usize % 6],
                });
            }
            assert_eq!(find_invalid(&v), find_invalid_reference(&v), "{v:x?}");
        }
    }

    #[test]
    fn decoders_disagree_on_purpose() {
        assert_eq!(find_invalid(b"\xc0"), 0);
        assert_eq!(next(b"\xc0", &mut 0), Err(Error::NotEnoughRoom));
        let mut out = Vec::new();
        replace_invalid(b"\xc0\x80a", u32::from(b'?'), &mut out).unwrap();
        assert_eq!(out, b"?a");
        // invalid_code_point reports 0: decode_next resets the code point.
        assert_eq!(
            next(b"\xed\xa0\x80", &mut 0),
            Err(Error::InvalidCodePoint(0))
        );
    }
}
