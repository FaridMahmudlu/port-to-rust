//! C ABI over the utfcpp port, called by the generated C++ shim headers
//! (`harness/make_shim.py`). Inputs are copied ranges (pointer + length);
//! outputs are Rust-allocated buffers released with `utf_free*`; errors are
//! returned as `{kind, payload}` and turned back into the C++ exceptions by the
//! shim.

use std::slice;
use utf8cpp::Error;

/// `kind`: 0 ok, 1 invalid_code_point, 2 invalid_utf8, 3 invalid_utf16, 4 not_enough_room.
#[repr(C)]
pub struct UtfErr {
    pub kind: i32,
    pub payload: u32,
}

impl From<Result<(), Error>> for UtfErr {
    fn from(r: Result<(), Error>) -> Self {
        let (kind, payload) = match r {
            Ok(()) => (0, 0),
            Err(Error::InvalidCodePoint(cp)) => (1, cp),
            Err(Error::InvalidUtf8(b)) => (2, u32::from(b)),
            Err(Error::InvalidUtf16(w)) => (3, u32::from(w)),
            Err(Error::NotEnoughRoom) => (4, 0),
        };
        UtfErr { kind, payload }
    }
}

/// A Rust `Vec<T>` handed to C++: free it with the matching `utf_free*`.
#[repr(C)]
pub struct Buf {
    pub ptr: *mut u8,
    pub len: usize,
    pub cap: usize,
}

fn give<T>(v: Vec<T>) -> Buf {
    let mut v = std::mem::ManuallyDrop::new(v);
    Buf {
        ptr: v.as_mut_ptr().cast(),
        len: v.len(),
        cap: v.capacity(),
    }
}

/// # Safety
/// `b` came from this library with element type `T` and was not freed yet.
unsafe fn take<T>(b: &Buf) {
    // SAFETY: rebuilds the Vec given away by `give::<T>`.
    drop(unsafe { Vec::from_raw_parts(b.ptr.cast::<T>(), b.len, b.cap) });
}

/// # Safety
/// `p` is valid for `n` elements (or `n == 0`).
unsafe fn sl<'a, T>(p: *const T, n: usize) -> &'a [T] {
    if n == 0 {
        &[]
    } else {
        // SAFETY: as documented.
        unsafe { slice::from_raw_parts(p, n) }
    }
}

macro_rules! free_fn {
    ($name:ident, $t:ty) => {
        /// Releases a buffer returned by this library.
        ///
        /// # Safety
        /// `b` came from this library with this element type.
        #[no_mangle]
        pub unsafe extern "C" fn $name(b: Buf) {
            // SAFETY: caller contract.
            unsafe { take::<$t>(&b) }
        }
    };
}
free_fn!(utf_free8, u8);
free_fn!(utf_free16, u16);
free_fn!(utf_free32, u32);

/// # Safety
/// `p` is valid for `n` bytes.
#[no_mangle]
pub unsafe extern "C" fn u8_find_invalid(p: *const u8, n: usize) -> usize {
    // SAFETY: caller contract.
    utf8cpp::find_invalid(unsafe { sl(p, n) })
}

/// # Safety
/// `p` is valid for `n` words.
#[no_mangle]
pub unsafe extern "C" fn u16_find_invalid(p: *const u16, n: usize) -> usize {
    // SAFETY: caller contract.
    utf8cpp::find_invalid16(unsafe { sl(p, n) })
}

/// # Safety
/// `p` is valid for `n` bytes.
#[no_mangle]
pub unsafe extern "C" fn u8_starts_with_bom(p: *const u8, n: usize) -> i32 {
    // SAFETY: caller contract.
    i32::from(utf8cpp::starts_with_bom(unsafe { sl(p, n) }))
}

/// # Safety
/// `out` has room for 4 bytes; `n` is writable.
#[no_mangle]
pub unsafe extern "C" fn u8_append(cp: u32, out: *mut u8, n: *mut usize) -> UtfErr {
    let mut v = Vec::with_capacity(4);
    let r = utf8cpp::append(cp, &mut v);
    // SAFETY: caller contract; at most 4 bytes are written.
    unsafe {
        std::ptr::copy_nonoverlapping(v.as_ptr(), out, v.len());
        *n = v.len();
    }
    r.into()
}

/// # Safety
/// `out` has room for 2 words; `n` is writable.
#[no_mangle]
pub unsafe extern "C" fn u16_append(cp: u32, out: *mut u16, n: *mut usize) -> UtfErr {
    let mut v = Vec::with_capacity(2);
    let r = utf8cpp::append16(cp, &mut v);
    // SAFETY: caller contract; at most 2 words are written.
    unsafe {
        std::ptr::copy_nonoverlapping(v.as_ptr(), out, v.len());
        *n = v.len();
    }
    r.into()
}

macro_rules! convert_fn {
    ($name:ident, $tin:ty, $tout:ty, $f:path) => {
        /// Conversion with partial output on error.
        ///
        /// # Safety
        /// `p` is valid for `n` elements; `out` is writable.
        #[no_mangle]
        pub unsafe extern "C" fn $name(p: *const $tin, n: usize, out: *mut Buf) -> UtfErr {
            let mut v: Vec<$tout> = Vec::new();
            // SAFETY: caller contract.
            let r = $f(unsafe { sl(p, n) }, &mut v);
            // SAFETY: caller contract.
            unsafe { *out = give(v) };
            r.into()
        }
    };
}
convert_fn!(u16_to_u8, u16, u8, utf8cpp::utf16to8);
convert_fn!(u8_to_u16, u8, u16, utf8cpp::utf8to16);
convert_fn!(u32_to_u8, u32, u8, utf8cpp::utf32to8);
convert_fn!(u8_to_u32, u8, u32, utf8cpp::utf8to32);

/// # Safety
/// `p` is valid for `n` bytes; `out` is writable.
#[no_mangle]
pub unsafe extern "C" fn u8_replace_invalid(
    p: *const u8,
    n: usize,
    repl: u32,
    out: *mut Buf,
) -> UtfErr {
    let mut v = Vec::new();
    // SAFETY: caller contract.
    let r = utf8cpp::replace_invalid(unsafe { sl(p, n) }, repl, &mut v);
    // SAFETY: caller contract.
    unsafe { *out = give(v) };
    r.into()
}

/// # Safety
/// `p` is valid for `n` words; `out` is writable.
#[no_mangle]
pub unsafe extern "C" fn u16_replace_invalid(
    p: *const u16,
    n: usize,
    repl: u32,
    out: *mut Buf,
) -> UtfErr {
    let mut v = Vec::new();
    // SAFETY: caller contract.
    let r = utf8cpp::replace_invalid16(unsafe { sl(p, n) }, repl, &mut v);
    // SAFETY: caller contract.
    unsafe { *out = give(v) };
    r.into()
}

macro_rules! step_fn {
    ($name:ident, $t:ty, $f:path) => {
        /// One decoding step; `*it` moves as the C++ iterator would.
        ///
        /// # Safety
        /// `p` is valid for `n` elements; `it` and `cp` are writable.
        #[no_mangle]
        pub unsafe extern "C" fn $name(
            p: *const $t,
            n: usize,
            it: *mut usize,
            cp: *mut u32,
        ) -> UtfErr {
            // SAFETY: caller contract.
            unsafe {
                match $f(sl(p, n), &mut *it) {
                    Ok(c) => {
                        *cp = c;
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
                .into()
            }
        }
    };
}
step_fn!(u8_next, u8, utf8cpp::next);
step_fn!(u16_next, u16, utf8cpp::next16);
step_fn!(u8_prior, u8, utf8cpp::prior);
step_fn!(u16_prior, u16, utf8cpp::prior16);

macro_rules! advance_fn {
    ($name:ident, $t:ty, $f:path) => {
        /// `advance`: `*it` keeps the progress made before an error.
        ///
        /// # Safety
        /// `p` is valid for `n` elements; `it` is writable.
        #[no_mangle]
        pub unsafe extern "C" fn $name(
            p: *const $t,
            n: usize,
            it: *mut usize,
            by: isize,
        ) -> UtfErr {
            // SAFETY: caller contract.
            unsafe { $f(sl(p, n), &mut *it, by).into() }
        }
    };
}
advance_fn!(u8_advance, u8, utf8cpp::advance);
advance_fn!(u16_advance, u16, utf8cpp::advance16);

macro_rules! distance_fn {
    ($name:ident, $t:ty, $f:path) => {
        /// `distance`.
        ///
        /// # Safety
        /// `p` is valid for `n` elements; `d` is writable.
        #[no_mangle]
        pub unsafe extern "C" fn $name(p: *const $t, n: usize, d: *mut isize) -> UtfErr {
            // SAFETY: caller contract.
            unsafe {
                match $f(sl(p, n)) {
                    Ok(v) => {
                        *d = v;
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
                .into()
            }
        }
    };
}
distance_fn!(u8_distance, u8, utf8cpp::distance);
distance_fn!(u16_distance, u16, utf8cpp::distance16);
