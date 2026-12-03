//! Drop-in C ABI for the jsmn port.
//!
//! jsmn is a header-only library configured by macros, so a C program builds
//! one of four variants. This library exports all four under distinct names:
//!
//! | C build flags                              | symbols                      |
//! |--------------------------------------------|------------------------------|
//! | (none)                                     | `jsmn_{init,parse}__default`  |
//! | `-DJSMN_STRICT`                            | `jsmn_{init,parse}__strict`   |
//! | `-DJSMN_PARENT_LINKS`                      | `jsmn_{init,parse}__links`    |
//! | `-DJSMN_STRICT -DJSMN_PARENT_LINKS`        | `jsmn_{init,parse}__strict_links` |
//!
//! A C file switches to Rust by including `jsmn.h` with `-DJSMN_HEADER` (so it
//! only declares the functions) and `-Djsmn_parse=jsmn_parse__<variant>
//! -Djsmn_init=jsmn_init__<variant>`. Nothing in the C source changes.
//!
//! The functions work on the caller's `jsmn_parser` and token array in place,
//! so incremental parsing and the `tokens == NULL` counting mode behave as in C.

use jsmn::{Parser, Tok, TokLinked, Token};
use std::ffi::c_char;

/// Reads what jsmn would read: from `pos`, up to `len` or the first NUL.
///
/// # Safety
/// `js` must be valid for reads up to `len` bytes or up to its first NUL at or
/// after `pos`, whichever comes first (the same contract jsmn's C code has).
unsafe fn input<'a>(js: *const c_char, len: usize, pos: u32) -> &'a [u8] {
    extern "C" {
        fn strnlen(s: *const c_char, maxlen: usize) -> usize;
    }
    let pos = (pos as usize).min(len);
    // SAFETY: strnlen reads no further than jsmn would: up to `len` or the
    // first NUL at or after `pos`.
    let mut end = pos + unsafe { strnlen(js.add(pos), len - pos) };
    if end < len {
        end += 1; // include the NUL so the parser sees it
    }
    // SAFETY: bytes [0, pos) are part of the caller's buffer; [pos, end) were
    // just read above.
    unsafe { std::slice::from_raw_parts(js.cast::<u8>(), end) }
}

/// # Safety
/// `tokens` is null or valid for `n` tokens of type `T`.
unsafe fn tokens<'a, T>(tokens: *mut T, n: u32) -> Option<&'a mut [T]> {
    // SAFETY: as documented above.
    (!tokens.is_null()).then(|| unsafe { std::slice::from_raw_parts_mut(tokens, n as usize) })
}

/// # Safety
/// Same contract as C `jsmn_parse`.
unsafe fn parse<const STRICT: bool, const LINKS: bool, T: Token>(
    p: *mut Parser,
    js: *const c_char,
    len: usize,
    toks: *mut T,
    n: u32,
) -> i32 {
    // SAFETY: the caller passes a valid parser, input and token buffer.
    unsafe {
        let p = &mut *p;
        let bytes = input(js, len, p.pos);
        jsmn::parse_with_len::<STRICT, LINKS, T>(p, bytes, len, tokens(toks, n))
    }
}

macro_rules! variant {
    ($init:ident, $parse:ident, $strict:literal, $links:literal, $tok:ty) => {
        /// `jsmn_init` for this build variant.
        ///
        /// # Safety
        /// `p` must point to a `jsmn_parser`.
        #[no_mangle]
        pub unsafe extern "C" fn $init(p: *mut Parser) {
            // SAFETY: the caller passes a valid parser.
            unsafe { *p = Parser::new() };
        }

        /// `jsmn_parse` for this build variant.
        ///
        /// # Safety
        /// Same contract as C `jsmn_parse`.
        #[no_mangle]
        pub unsafe extern "C" fn $parse(
            p: *mut Parser,
            js: *const c_char,
            len: usize,
            tokens: *mut $tok,
            num_tokens: u32,
        ) -> i32 {
            // SAFETY: forwarded contract.
            unsafe { parse::<$strict, $links, $tok>(p, js, len, tokens, num_tokens) }
        }
    };
}

variant!(jsmn_init__default, jsmn_parse__default, false, false, Tok);
variant!(jsmn_init__strict, jsmn_parse__strict, true, false, Tok);
variant!(jsmn_init__links, jsmn_parse__links, false, true, TokLinked);
variant!(
    jsmn_init__strict_links,
    jsmn_parse__strict_links,
    true,
    true,
    TokLinked
);
