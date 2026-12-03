//! C ABI for the Go strangler shim. Go keeps the `Version`/`Constraint` structs
//! (the tests compare them with reflect.DeepEqual and read private fields);
//! parsing, comparison and constraint checks run here. Versions cross the
//! boundary as their fields.
#![allow(clippy::missing_safety_doc)]

use goversion::{Op, Version};
use std::slice;

#[repr(C)]
pub struct GvBuf {
    pub ptr: *mut u8,
    pub len: usize,
    pub cap: usize,
}

impl GvBuf {
    fn from_vec(v: Vec<u8>) -> GvBuf {
        let mut v = std::mem::ManuallyDrop::new(v);
        GvBuf {
            ptr: v.as_mut_ptr(),
            len: v.len(),
            cap: v.capacity(),
        }
    }
}

/// A version as Go holds it: borrowed views of its fields.
#[repr(C)]
pub struct GvVersion {
    pub segments: *const i64,
    pub nseg: usize,
    pub si: i64,
    pub pre: *const u8,
    pub npre: usize,
    pub meta: *const u8,
    pub nmeta: usize,
}

unsafe fn bytes<'a, T>(p: *const T, n: usize) -> &'a [T] {
    if n == 0 {
        &[]
    } else {
        // SAFETY: Go passes pointers to `n` live elements that outlive the call.
        unsafe { slice::from_raw_parts(p, n) }
    }
}

unsafe fn to_version(v: &GvVersion) -> Version {
    // SAFETY: fields point into Go memory that is live for this call.
    unsafe {
        Version {
            metadata: bytes(v.meta, v.nmeta).to_vec(),
            pre: bytes(v.pre, v.npre).to_vec(),
            segments: bytes(v.segments, v.nseg).to_vec(),
            si: v.si as usize,
            original: Vec::new(),
            prefix: Vec::new(),
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn gv_free(b: GvBuf) {
    if !b.ptr.is_null() {
        // SAFETY: produced by GvBuf::from_vec, freed once.
        drop(unsafe { Vec::from_raw_parts(b.ptr, b.len, b.cap) });
    }
}

/// Parsed version as owned buffers: segments are little-endian i64 bytes.
#[repr(C)]
pub struct GvParsed {
    pub segments: GvBuf,
    pub si: i64,
    pub pre: GvBuf,
    pub meta: GvBuf,
}

/// mode 0 = NewVersion's regexp, 1 = NewSemver's. Returns false and the error text in `err`.
#[no_mangle]
pub unsafe extern "C" fn gv_parse(
    p: *const u8,
    n: usize,
    mode: i32,
    out: *mut GvParsed,
    err: *mut GvBuf,
) -> bool {
    // SAFETY: input bytes live for the call; out/err are Go-owned out-parameters.
    unsafe {
        let v = bytes(p, n);
        let r = if mode == 0 {
            goversion::new_version(v, b"")
        } else {
            goversion::new_semver(v)
        };
        match r {
            Ok(ver) => {
                let segs: Vec<u8> = ver.segments.iter().flat_map(|s| s.to_le_bytes()).collect();
                *out = GvParsed {
                    segments: GvBuf::from_vec(segs),
                    si: ver.si as i64,
                    pre: GvBuf::from_vec(ver.pre),
                    meta: GvBuf::from_vec(ver.metadata),
                };
                true
            }
            Err(e) => {
                *err = GvBuf::from_vec(e.0);
                false
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn gv_compare(a: GvVersion, b: GvVersion) -> i32 {
    // SAFETY: the field pointers reference Go memory live for the call.
    unsafe { to_version(&a).compare(&to_version(&b)) }
}

/// Splits a constraint: returns the operator rune and the version text, or an error.
#[no_mangle]
pub unsafe extern "C" fn gv_parse_constraint(
    p: *const u8,
    n: usize,
    op: *mut i32,
    ver: *mut GvBuf,
    err: *mut GvBuf,
) -> bool {
    // SAFETY: as in gv_parse.
    unsafe {
        match goversion::split_constraint(bytes(p, n)) {
            Ok((o, v)) => {
                *op = o as i32;
                *ver = GvBuf::from_vec(v);
                true
            }
            Err(e) => {
                *err = GvBuf::from_vec(e.0);
                false
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn gv_check(op: i32, v: GvVersion, c: GvVersion) -> bool {
    let op = match char::from_u32(op as u32) {
        Some('≠') => Op::NotEqual,
        Some('>') => Op::GreaterThan,
        Some('<') => Op::LessThan,
        Some('≥') => Op::GreaterThanEqual,
        Some('≤') => Op::LessThanEqual,
        Some('~') => Op::Pessimistic,
        _ => Op::Equal,
    };
    // SAFETY: the field pointers reference Go memory live for the call.
    unsafe { goversion::check_op(op, &to_version(&v), &to_version(&c)) }
}
