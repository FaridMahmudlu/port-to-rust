//! Drop-in C ABI for the tiny-AES-c port.
//!
//! The C library is built for one key size (`-DAES192=1`, `-DAES256=1`, or
//! AES-128 by default), which also sets the size of `struct AES_ctx`
//! (`RoundKey[176|208|240]` followed by `Iv[16]`). This library exports every
//! function once per key size, suffixed `__128`, `__192` and `__256`. A C file
//! switches to Rust with `-DAES_init_ctx=AES_init_ctx__128` (and so on for each
//! function) and links this library instead of compiling `aes.c`.

use std::slice;
use tinyaes::{key_exp_size, BLOCKLEN};

/// The C struct's two fields, as Rust slices.
///
/// # Safety
/// `ctx` points to a `struct AES_ctx` of the matching key size.
unsafe fn parts<'a, const NK: usize>(ctx: *mut u8) -> (&'a mut [u8], &'a mut [u8; BLOCKLEN]) {
    let n = key_exp_size(NK);
    // SAFETY: RoundKey is the first n bytes, Iv the next 16 (no padding: u8).
    unsafe {
        (
            slice::from_raw_parts_mut(ctx, n),
            &mut *ctx.add(n).cast::<[u8; BLOCKLEN]>(),
        )
    }
}

/// The bytes the C code touches for `length`: whole blocks, rounded up.
///
/// # Safety
/// `buf` is valid for that many bytes, as the C function also requires.
unsafe fn blocks<'a>(buf: *mut u8, length: usize) -> &'a mut [u8] {
    // SAFETY: see above.
    unsafe { slice::from_raw_parts_mut(buf, length.div_ceil(BLOCKLEN) * BLOCKLEN) }
}

macro_rules! key_size {
    ($nk:literal, $init:ident, $init_iv:ident, $set_iv:ident, $ecb_e:ident, $ecb_d:ident,
     $cbc_e:ident, $cbc_d:ident, $ctr:ident) => {
        /// `AES_init_ctx`.
        ///
        /// # Safety
        /// `ctx` is a context of this key size; `key` has `4 * NK` bytes.
        #[no_mangle]
        pub unsafe extern "C" fn $init(ctx: *mut u8, key: *const u8) {
            // SAFETY: caller contract.
            unsafe {
                let (rk, _) = parts::<$nk>(ctx);
                tinyaes::key_expansion::<$nk>(rk, slice::from_raw_parts(key, 4 * $nk));
            }
        }

        /// `AES_init_ctx_iv`.
        ///
        /// # Safety
        /// As `AES_init_ctx`; `iv` has 16 bytes.
        #[no_mangle]
        pub unsafe extern "C" fn $init_iv(ctx: *mut u8, key: *const u8, iv: *const u8) {
            // SAFETY: caller contract.
            unsafe {
                $init(ctx, key);
                $set_iv(ctx, iv);
            }
        }

        /// `AES_ctx_set_iv`.
        ///
        /// # Safety
        /// `ctx` is a context of this key size; `iv` has 16 bytes.
        #[no_mangle]
        pub unsafe extern "C" fn $set_iv(ctx: *mut u8, iv: *const u8) {
            // SAFETY: caller contract.
            unsafe {
                let (_, ctx_iv) = parts::<$nk>(ctx);
                *ctx_iv = *iv.cast::<[u8; BLOCKLEN]>();
            }
        }

        /// `AES_ECB_encrypt`.
        ///
        /// # Safety
        /// `ctx` is an initialized context; `buf` has 16 bytes.
        #[no_mangle]
        pub unsafe extern "C" fn $ecb_e(ctx: *const u8, buf: *mut u8) {
            // SAFETY: caller contract; only the round key is read.
            unsafe {
                let rk = slice::from_raw_parts(ctx, key_exp_size($nk));
                tinyaes::ecb_encrypt::<$nk>(rk, &mut *buf.cast());
            }
        }

        /// `AES_ECB_decrypt`.
        ///
        /// # Safety
        /// `ctx` is an initialized context; `buf` has 16 bytes.
        #[no_mangle]
        pub unsafe extern "C" fn $ecb_d(ctx: *const u8, buf: *mut u8) {
            // SAFETY: caller contract; only the round key is read.
            unsafe {
                let rk = slice::from_raw_parts(ctx, key_exp_size($nk));
                tinyaes::ecb_decrypt::<$nk>(rk, &mut *buf.cast());
            }
        }

        /// `AES_CBC_encrypt_buffer`.
        ///
        /// # Safety
        /// `ctx` is an initialized context; `buf` holds `length` rounded up to 16.
        #[no_mangle]
        pub unsafe extern "C" fn $cbc_e(ctx: *mut u8, buf: *mut u8, length: usize) {
            // SAFETY: caller contract.
            unsafe {
                let (rk, iv) = parts::<$nk>(ctx);
                tinyaes::cbc_encrypt::<$nk>(rk, iv, blocks(buf, length));
            }
        }

        /// `AES_CBC_decrypt_buffer`.
        ///
        /// # Safety
        /// `ctx` is an initialized context; `buf` holds `length` rounded up to 16.
        #[no_mangle]
        pub unsafe extern "C" fn $cbc_d(ctx: *mut u8, buf: *mut u8, length: usize) {
            // SAFETY: caller contract.
            unsafe {
                let (rk, iv) = parts::<$nk>(ctx);
                tinyaes::cbc_decrypt::<$nk>(rk, iv, blocks(buf, length));
            }
        }

        /// `AES_CTR_xcrypt_buffer`.
        ///
        /// # Safety
        /// `ctx` is an initialized context; `buf` has `length` bytes.
        #[no_mangle]
        pub unsafe extern "C" fn $ctr(ctx: *mut u8, buf: *mut u8, length: usize) {
            // SAFETY: caller contract.
            unsafe {
                let (rk, iv) = parts::<$nk>(ctx);
                let buf = if length == 0 {
                    &mut [][..]
                } else {
                    slice::from_raw_parts_mut(buf, length)
                };
                tinyaes::ctr_xcrypt::<$nk>(rk, iv, buf);
            }
        }
    };
}

key_size!(
    4,
    AES_init_ctx__128,
    AES_init_ctx_iv__128,
    AES_ctx_set_iv__128,
    AES_ECB_encrypt__128,
    AES_ECB_decrypt__128,
    AES_CBC_encrypt_buffer__128,
    AES_CBC_decrypt_buffer__128,
    AES_CTR_xcrypt_buffer__128
);
key_size!(
    6,
    AES_init_ctx__192,
    AES_init_ctx_iv__192,
    AES_ctx_set_iv__192,
    AES_ECB_encrypt__192,
    AES_ECB_decrypt__192,
    AES_CBC_encrypt_buffer__192,
    AES_CBC_decrypt_buffer__192,
    AES_CTR_xcrypt_buffer__192
);
key_size!(
    8,
    AES_init_ctx__256,
    AES_init_ctx_iv__256,
    AES_ctx_set_iv__256,
    AES_ECB_encrypt__256,
    AES_ECB_decrypt__256,
    AES_CBC_encrypt_buffer__256,
    AES_CBC_decrypt_buffer__256,
    AES_CTR_xcrypt_buffer__256
);
