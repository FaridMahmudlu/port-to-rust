//! Port of the measuring core of [wcwidth](https://github.com/jquast/wcwidth):
//! `wcwidth()` (one code point) and `wcswidth()` (a string, grapheme-aware).
//!
//! Input is code points, not `char`: Python strings can hold lone surrogates
//! and wcwidth measures them (from its tables) instead of failing. The tables
//! are generated from the Python package (`harness/gen_tables.py`).

mod tables;
use tables::*;

fn bisearch(ucs: u32, table: &[(u32, u32)]) -> bool {
    // wcwidth's own bisearch: bounds check, then binary search over ranges.
    if table.is_empty() || ucs < table[0].0 || ucs > table[table.len() - 1].1 {
        return false;
    }
    table
        .binary_search_by(|&(lo, hi)| {
            if hi < ucs {
                std::cmp::Ordering::Less
            } else if lo > ucs {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// `_clamp_ambiguous_width` after `operator.index`.
pub fn clamp_ambiguous(w: i64) -> u8 {
    w.clamp(1, 2) as u8
}

/// Widths of the BMP for both ambiguous settings, built once from
/// [`wcwidth_search`] itself: low nibble for `amb == 1`, high for `amb == 2`,
/// each stored as `width + 1` (so -1..=2 fits in 0..=3).
fn bmp() -> &'static [u8] {
    static BMP: std::sync::OnceLock<Box<[u8]>> = std::sync::OnceLock::new();
    BMP.get_or_init(|| {
        (0..0x1_0000u32)
            .map(|c| {
                let enc = |w: i32| (w + 1) as u8;
                enc(wcwidth_search(c, 1)) | enc(wcwidth_search(c, 2)) << 4
            })
            .collect()
    })
}

/// `wcwidth(chr(ucs), ambiguous_width=amb)`, with `amb` already clamped.
/// `ucs` is 0 for the empty string, as in the Python.
pub fn wcwidth(ucs: u32, amb: u8) -> i32 {
    if (32..0x7f).contains(&ucs) {
        return 1;
    }
    if let Some(&b) = bmp().get(ucs as usize) {
        let nib = if amb == 2 { b >> 4 } else { b & 0xf };
        return i32::from(nib) - 1;
    }
    wcwidth_search(ucs, amb)
}

/// The table-search form of [`wcwidth`], line for line the Python.
pub fn wcwidth_search(ucs: u32, amb: u8) -> i32 {
    if (32..0x7f).contains(&ucs) {
        return 1;
    }
    if (ucs != 0 && ucs < 32) || (0x7f..0xa0).contains(&ucs) {
        return -1;
    }
    if bisearch(ucs, &ZERO_WIDTH) {
        return 0;
    }
    if bisearch(ucs, &WIDE_EASTASIAN) {
        return 2;
    }
    if amb == 2 && bisearch(ucs, &AMBIGUOUS) {
        return 2;
    }
    1
}

fn in_set(ucs: u32, set: &[(u32, u32)]) -> bool {
    bisearch(ucs, set)
}

/// `wcswidth(pwcs, n, ambiguous_width=amb)` over the code points of `pwcs`,
/// with `amb` already clamped. `n` is the Python `n` (None, or any int).
pub fn wcswidth(pwcs: &[u32], n: Option<i64>, amb: u8) -> i64 {
    // `pwcs.isascii() and pwcs.isprintable()` fast path.
    if n.is_none() && pwcs.iter().all(|&c| (0x20..0x7f).contains(&c)) {
        return pwcs.len() as i64;
    }
    let len = pwcs.len() as i64;
    let end = n.map_or(len, |n| n.min(len));
    let mut total: i64 = 0;
    let mut idx: i64 = 0;
    let mut last_measured_idx: i64 = -2;
    let mut last_measured_ucs: i64 = -1;
    let mut last_measured_w = 0;
    let mut prev_was_virama = false;
    let mut ri_unpaired = false;
    let mut cluster_width: i64 = 0;
    while idx < end {
        let ucs = pwcs[idx as usize];
        let ri_unpaired_before = ri_unpaired;
        ri_unpaired = false;
        if ucs == 0x200d {
            if prev_was_virama {
                idx += 1;
            } else if idx + 1 < end {
                last_measured_w = 0;
                prev_was_virama = false;
                idx += 2;
            } else {
                prev_was_virama = false;
                idx += 1;
            }
            continue;
        }
        if ucs == 0xfe0f && last_measured_idx >= 0 {
            if bisearch(last_measured_ucs as u32, &VS16_NARROW_TO_WIDE) {
                cluster_width = 2;
            }
            last_measured_idx = -2;
            idx += 1;
            continue;
        }
        if ucs == 0xfe0e && last_measured_idx >= 0 {
            if bisearch(last_measured_ucs as u32, &VS15_WIDE_TO_NARROW) && last_measured_w == 2 {
                total -= 1;
            }
            last_measured_idx = -2;
            idx += 1;
            continue;
        }
        if ucs > 0xffff {
            if in_set(ucs, &REGIONAL_INDICATOR) {
                ri_unpaired = !ri_unpaired_before;
                if ri_unpaired_before {
                    last_measured_ucs = i64::from(ucs);
                    idx += 1;
                    continue;
                }
            } else if (FITZPATRICK.0..=FITZPATRICK.1).contains(&ucs)
                && last_measured_ucs >= 0
                && in_set(last_measured_ucs as u32, &EMOJI_ZWJ)
            {
                idx += 1;
                continue;
            }
        }
        let w = wcwidth(ucs, amb);
        if w < 0 {
            return -1;
        }
        if w > 0 {
            if prev_was_virama {
                cluster_width = 2;
            } else if cluster_width != 0 {
                total += cluster_width;
                cluster_width = i64::from(w);
            } else {
                cluster_width = i64::from(w);
            }
            last_measured_idx = idx;
            last_measured_ucs = i64::from(ucs);
            last_measured_w = w;
            prev_was_virama = false;
        } else if in_set(ucs, &ISC_VIRAMA) {
            prev_was_virama = true;
        } else if last_measured_idx >= 0 && bisearch(ucs, &CATEGORY_MC) {
            cluster_width = 2;
            last_measured_idx = -2;
            prev_was_virama = false;
        } else {
            prev_was_virama = false;
        }
        idx += 1;
    }
    if cluster_width != 0 {
        total += cluster_width;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cps(s: &str) -> Vec<u32> {
        s.chars().map(u32::from).collect()
    }

    #[test]
    fn basics() {
        assert_eq!(wcswidth(&cps("abc"), None, 1), 3);
        assert_eq!(wcswidth(&cps("コンニチハ"), None, 1), 10);
        assert_eq!(wcswidth(&cps("a\x1bb"), None, 1), -1);
        assert_eq!(wcwidth(0, 1), 0);
    }

    #[test]
    fn bmp_table_matches_search() {
        for c in 0..0x11_0000u32 {
            for amb in [1, 2] {
                assert_eq!(
                    wcwidth(c, amb),
                    wcwidth_search(c, amb),
                    "U+{c:04X} amb={amb}"
                );
            }
        }
    }
}
