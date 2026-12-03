//! C ABI for the Go strangler shim. Strings cross as (pointer, length) byte
//! slices because Go strings are arbitrary bytes, not C strings. Every buffer
//! returned to Go is owned by Rust and must be released with `hz_free`.
//!
//! Error convention: functions that can fail return `false` and fill `err`
//! with a kind byte followed by data (see `encode_err`); the Go side rebuilds
//! the same error type the original returned (`*strconv.NumError` etc.).
#![allow(clippy::missing_safety_doc)]

use humanize::{Error, NumErrKind};
use std::slice;

#[repr(C)]
pub struct HzBuf {
    pub ptr: *mut u8,
    pub len: usize,
    pub cap: usize,
}

impl HzBuf {
    const EMPTY: HzBuf = HzBuf {
        ptr: std::ptr::null_mut(),
        len: 0,
        cap: 0,
    };

    fn from_vec(v: Vec<u8>) -> HzBuf {
        let mut v = std::mem::ManuallyDrop::new(v);
        HzBuf {
            ptr: v.as_mut_ptr(),
            len: v.len(),
            cap: v.capacity(),
        }
    }
}

unsafe fn bytes<'a>(p: *const u8, n: usize) -> &'a [u8] {
    if n == 0 {
        &[]
    } else {
        // SAFETY: Go passes a pointer to `n` live bytes (unsafe.StringData) that
        // outlive this call; Rust only reads them.
        unsafe { slice::from_raw_parts(p, n) }
    }
}

/// Kind byte: 'S' NumError syntax, 'R' NumError range (then func name, NUL,
/// num bytes), 'L' too large, 'U' unhandled size, 'I' invalid input
/// (then the %v operand), 'P' panic (then message).
fn encode_err(e: &Error) -> Vec<u8> {
    match e {
        Error::Num(n) => {
            let k = if n.kind == NumErrKind::Syntax {
                b'S'
            } else {
                b'R'
            };
            [&[k][..], n.func.as_bytes(), &[0], &n.num].concat()
        }
        Error::TooLarge(s) => [&b"L"[..], s].concat(),
        Error::UnhandledSize(s) => [&b"U"[..], s].concat(),
        Error::Invalid => b"I".to_vec(),
    }
}

unsafe fn put(dst: *mut HzBuf, v: Vec<u8>) {
    // SAFETY: `dst` points to a Go-owned HzBuf out-parameter.
    unsafe { *dst = HzBuf::from_vec(v) };
}

#[no_mangle]
pub unsafe extern "C" fn hz_free(b: HzBuf) {
    if !b.ptr.is_null() {
        // SAFETY: (ptr, len, cap) came from HzBuf::from_vec and is freed once.
        drop(unsafe { Vec::from_raw_parts(b.ptr, b.len, b.cap) });
    }
}

#[no_mangle]
pub extern "C" fn hz_bytes(s: u64) -> HzBuf {
    HzBuf::from_vec(humanize::bytes(s).into_bytes())
}
#[no_mangle]
pub extern "C" fn hz_bytes_n(s: u64, n: i64) -> HzBuf {
    HzBuf::from_vec(humanize::bytes_n(s, n).into_bytes())
}
#[no_mangle]
pub extern "C" fn hz_ibytes(s: u64) -> HzBuf {
    HzBuf::from_vec(humanize::ibytes(s).into_bytes())
}
#[no_mangle]
pub extern "C" fn hz_ibytes_n(s: u64, n: i64) -> HzBuf {
    HzBuf::from_vec(humanize::ibytes_n(s, n).into_bytes())
}

#[no_mangle]
pub unsafe extern "C" fn hz_parse_bytes(
    p: *const u8,
    n: usize,
    out: *mut u64,
    err: *mut HzBuf,
) -> bool {
    // SAFETY: see `bytes`; `out`/`err` are Go-owned out-parameters.
    unsafe {
        match humanize::parse_bytes(bytes(p, n)) {
            Ok(v) => {
                *out = v;
                true
            }
            Err(e) => {
                *out = 0;
                put(err, encode_err(&e));
                false
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn hz_comma(v: i64) -> HzBuf {
    HzBuf::from_vec(humanize::comma(v).into_bytes())
}
#[no_mangle]
pub extern "C" fn hz_commaf(v: f64) -> HzBuf {
    HzBuf::from_vec(humanize::commaf(v).into_bytes())
}
#[no_mangle]
pub extern "C" fn hz_commaf_with_digits(v: f64, d: i64) -> HzBuf {
    HzBuf::from_vec(humanize::commaf_with_digits(v, d).into_bytes())
}

#[no_mangle]
pub unsafe extern "C" fn hz_parse_comma(
    p: *const u8,
    n: usize,
    out: *mut i64,
    err: *mut HzBuf,
) -> bool {
    // SAFETY: as in hz_parse_bytes.
    unsafe {
        match humanize::parse_comma(bytes(p, n)) {
            Ok(v) => {
                *out = v;
                true
            }
            Err((v, e)) => {
                *out = v;
                put(err, encode_err(&e));
                false
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn hz_parse_commaf(
    p: *const u8,
    n: usize,
    out: *mut f64,
    err: *mut HzBuf,
) -> bool {
    // SAFETY: as in hz_parse_bytes.
    unsafe {
        match humanize::parse_commaf(bytes(p, n)) {
            Ok(v) => {
                *out = v;
                true
            }
            Err((v, e)) => {
                *out = v;
                put(err, encode_err(&e));
                false
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn hz_ftoa(v: f64) -> HzBuf {
    HzBuf::from_vec(humanize::ftoa(v).into_bytes())
}
#[no_mangle]
pub extern "C" fn hz_ftoa_with_digits(v: f64, d: i64) -> HzBuf {
    HzBuf::from_vec(humanize::ftoa_with_digits(v, d).into_bytes())
}

#[no_mangle]
pub unsafe extern "C" fn hz_compute_si(v: f64, out: *mut f64) -> HzBuf {
    let (val, prefix) = humanize::compute_si(v);
    // SAFETY: Go-owned out-parameter.
    unsafe { *out = val };
    HzBuf::from_vec(prefix.as_bytes().to_vec())
}

#[no_mangle]
pub unsafe extern "C" fn hz_si(v: f64, p: *const u8, n: usize) -> HzBuf {
    // SAFETY: see `bytes`.
    HzBuf::from_vec(humanize::si(v, unsafe { bytes(p, n) }))
}

#[no_mangle]
pub unsafe extern "C" fn hz_si_with_digits(v: f64, d: i64, p: *const u8, n: usize) -> HzBuf {
    // SAFETY: see `bytes`.
    HzBuf::from_vec(humanize::si_with_digits(v, d, unsafe { bytes(p, n) }))
}

#[no_mangle]
pub unsafe extern "C" fn hz_parse_si(
    p: *const u8,
    n: usize,
    out: *mut f64,
    unit: *mut HzBuf,
    err: *mut HzBuf,
) -> bool {
    // SAFETY: as in hz_parse_bytes.
    unsafe {
        match humanize::parse_si(bytes(p, n)) {
            Ok((v, u)) => {
                *out = v;
                put(unit, u);
                true
            }
            Err((v, u, e)) => {
                *out = v;
                put(unit, u);
                put(err, encode_err(&e));
                false
            }
        }
    }
}

/// Returns false with the panic message in `err` where Go would panic.
#[no_mangle]
pub unsafe extern "C" fn hz_format_float(
    p: *const u8,
    n: usize,
    v: f64,
    out: *mut HzBuf,
    err: *mut HzBuf,
) -> bool {
    // SAFETY: as in hz_parse_bytes.
    unsafe {
        match humanize::format_float(bytes(p, n), v) {
            Ok(s) => {
                put(out, s.into_bytes());
                true
            }
            Err(panic) => {
                *out = HzBuf::EMPTY;
                put(err, panic.0.into_bytes());
                false
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn hz_ordinal(x: i64) -> HzBuf {
    HzBuf::from_vec(humanize::ordinal(x).into_bytes())
}
