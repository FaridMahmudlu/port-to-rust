//! Port of [tiny-AES-c](https://github.com/kokke/tiny-AES-c): AES-128/192/256 in
//! ECB, CBC and CTR modes.
//!
//! The C library picks the key size at compile time (`-DAES192=1`,
//! `-DAES256=1`). Here it is the const generic `NK` (key length in 32-bit
//! words: 4, 6 or 8), so one crate serves all three builds.
//!
//! Behaviour kept from the C code:
//! - CBC and ECB work on whole 16-byte blocks. The C functions round a length
//!   that is not a multiple of 16 *up* and touch the bytes past it; the safe API
//!   here rejects such lengths, and the C ABI layer keeps C's footprint.
//! - CTR increments the IV as a 128-bit big-endian counter that wraps to zero,
//!   and each call starts a fresh keystream block: unused keystream bytes from
//!   the previous call are dropped, but the counter has already advanced.
//! - CBC encryption leaves the last ciphertext block in the IV; decryption
//!   leaves the last input block there.
//!
//! This is a straight port: like the original, it is not constant-time (table
//! lookups indexed by secret data). Use a vetted crate for new code.

mod tables;
use tables::{RCON, RSBOX, SBOX};

/// Block length in bytes.
pub const BLOCKLEN: usize = 16;

/// Rounds for a key of `nk` words.
pub const fn rounds(nk: usize) -> usize {
    nk + 6
}

/// Bytes of expanded key for a key of `nk` words (176, 208 or 240).
pub const fn key_exp_size(nk: usize) -> usize {
    16 * (rounds(nk) + 1)
}

type Block = [u8; BLOCKLEN];

/// `KeyExpansion`: fills `round_key` (at least `key_exp_size(NK)` bytes).
pub fn key_expansion<const NK: usize>(round_key: &mut [u8], key: &[u8]) {
    // Work on 32-bit words in a local array: same algorithm, no per-byte
    // bounds checks on the caller's slice.
    let words = 4 * (rounds(NK) + 1);
    let mut w = [[0u8; 4]; 60];
    for (i, k) in key[..4 * NK].chunks_exact(4).enumerate() {
        w[i] = [k[0], k[1], k[2], k[3]];
    }
    // The previous word stays in a register: the loop-carried dependency then
    // does not go through memory.
    let mut t = w[NK - 1];
    for i in NK..words {
        let sub = |t: [u8; 4]| {
            [
                SBOX[t[0] as usize],
                SBOX[t[1] as usize],
                SBOX[t[2] as usize],
                SBOX[t[3] as usize],
            ]
        };
        if i % NK == 0 {
            t = sub([t[1], t[2], t[3], t[0]]); // RotWord, then SubWord
            t[0] ^= RCON[i / NK];
        }
        if NK == 8 && i % NK == 4 {
            t = sub(t);
        }
        let p = w[i - NK];
        t = [p[0] ^ t[0], p[1] ^ t[1], p[2] ^ t[2], p[3] ^ t[3]];
        w[i] = t;
    }
    for (dst, src) in round_key[..4 * words].chunks_exact_mut(4).zip(&w[..words]) {
        dst.copy_from_slice(src);
    }
}

fn add_round_key(round: usize, s: &mut Block, rk: &[u8]) {
    let rk = &rk[round * 16..round * 16 + 16];
    for (b, k) in s.iter_mut().zip(rk) {
        *b ^= k;
    }
}

// The state is the C `state_t[4][4]` over the buffer: `s[4 * col + row]`.

fn shift_rows(s: &mut Block) {
    let o = *s;
    for col in 0..4 {
        for row in 1..4 {
            s[4 * col + row] = o[4 * ((col + row) % 4) + row];
        }
    }
}

fn inv_shift_rows(s: &mut Block) {
    let o = *s;
    for col in 0..4 {
        for row in 1..4 {
            s[4 * ((col + row) % 4) + row] = o[4 * col + row];
        }
    }
}

fn xtime(x: u8) -> u8 {
    (x << 1) ^ (((x >> 7) & 1) * 0x1b)
}

fn mix_columns(s: &mut Block) {
    for c in s.chunks_exact_mut(4) {
        let t = c[0];
        let all = c[0] ^ c[1] ^ c[2] ^ c[3];
        c[0] ^= xtime(c[0] ^ c[1]) ^ all;
        c[1] ^= xtime(c[1] ^ c[2]) ^ all;
        c[2] ^= xtime(c[2] ^ c[3]) ^ all;
        c[3] ^= xtime(c[3] ^ t) ^ all;
    }
}

/// The C `Multiply` macro: GF(2^8) product for `y < 32`.
fn multiply(x: u8, y: u8) -> u8 {
    let x2 = xtime(x);
    let x4 = xtime(x2);
    let x8 = xtime(x4);
    let x16 = xtime(x8);
    ((y & 1) * x)
        ^ ((y >> 1 & 1) * x2)
        ^ ((y >> 2 & 1) * x4)
        ^ ((y >> 3 & 1) * x8)
        ^ ((y >> 4 & 1) * x16)
}

fn inv_mix_columns(s: &mut Block) {
    for c in s.chunks_exact_mut(4) {
        let [a, b, cc, d] = [c[0], c[1], c[2], c[3]];
        c[0] = multiply(a, 0x0e) ^ multiply(b, 0x0b) ^ multiply(cc, 0x0d) ^ multiply(d, 0x09);
        c[1] = multiply(a, 0x09) ^ multiply(b, 0x0e) ^ multiply(cc, 0x0b) ^ multiply(d, 0x0d);
        c[2] = multiply(a, 0x0d) ^ multiply(b, 0x09) ^ multiply(cc, 0x0e) ^ multiply(d, 0x0b);
        c[3] = multiply(a, 0x0b) ^ multiply(b, 0x0d) ^ multiply(cc, 0x09) ^ multiply(d, 0x0e);
    }
}

fn cipher<const NK: usize>(s: &mut Block, rk: &[u8]) {
    let nr = rounds(NK);
    add_round_key(0, s, rk);
    for round in 1..=nr {
        for b in s.iter_mut() {
            *b = SBOX[*b as usize];
        }
        shift_rows(s);
        if round == nr {
            break;
        }
        mix_columns(s);
        add_round_key(round, s, rk);
    }
    add_round_key(nr, s, rk);
}

fn inv_cipher<const NK: usize>(s: &mut Block, rk: &[u8]) {
    let nr = rounds(NK);
    add_round_key(nr, s, rk);
    for round in (0..nr).rev() {
        inv_shift_rows(s);
        for b in s.iter_mut() {
            *b = RSBOX[*b as usize];
        }
        add_round_key(round, s, rk);
        if round == 0 {
            break;
        }
        inv_mix_columns(s);
    }
}

fn block(buf: &mut [u8]) -> &mut Block {
    buf.try_into().expect("16-byte block")
}

/// `AES_ECB_encrypt`: one block in place.
pub fn ecb_encrypt<const NK: usize>(rk: &[u8], buf: &mut Block) {
    cipher::<NK>(buf, rk);
}

/// `AES_ECB_decrypt`: one block in place.
pub fn ecb_decrypt<const NK: usize>(rk: &[u8], buf: &mut Block) {
    inv_cipher::<NK>(buf, rk);
}

/// `AES_CBC_encrypt_buffer`. `buf.len()` must be a multiple of 16.
pub fn cbc_encrypt<const NK: usize>(rk: &[u8], iv: &mut Block, buf: &mut [u8]) {
    assert!(buf.len().is_multiple_of(BLOCKLEN), "CBC needs whole blocks");
    for chunk in buf.chunks_exact_mut(BLOCKLEN) {
        let b = block(chunk);
        for (x, v) in b.iter_mut().zip(iv.iter()) {
            *x ^= v;
        }
        cipher::<NK>(b, rk);
        *iv = *b;
    }
}

/// `AES_CBC_decrypt_buffer`. `buf.len()` must be a multiple of 16.
pub fn cbc_decrypt<const NK: usize>(rk: &[u8], iv: &mut Block, buf: &mut [u8]) {
    assert!(buf.len().is_multiple_of(BLOCKLEN), "CBC needs whole blocks");
    for chunk in buf.chunks_exact_mut(BLOCKLEN) {
        let b = block(chunk);
        let next_iv = *b;
        inv_cipher::<NK>(b, rk);
        for (x, v) in b.iter_mut().zip(iv.iter()) {
            *x ^= v;
        }
        *iv = next_iv;
    }
}

/// `AES_CTR_xcrypt_buffer`: same operation for both directions.
pub fn ctr_xcrypt<const NK: usize>(rk: &[u8], iv: &mut Block, buf: &mut [u8]) {
    for chunk in buf.chunks_mut(BLOCKLEN) {
        let mut ks = *iv;
        cipher::<NK>(&mut ks, rk);
        // 128-bit big-endian increment that wraps to zero.
        *iv = u128::from_be_bytes(*iv).wrapping_add(1).to_be_bytes();
        for (x, k) in chunk.iter_mut().zip(ks) {
            *x ^= k;
        }
    }
}

/// `struct AES_ctx` for a key of `NK` words, with a safe API.
#[derive(Clone)]
pub struct Aes<const NK: usize> {
    round_key: [u8; 240],
    /// The IV / counter, as `ctx->Iv`.
    pub iv: Block,
}

pub type Aes128 = Aes<4>;
pub type Aes192 = Aes<6>;
pub type Aes256 = Aes<8>;

impl<const NK: usize> Aes<NK> {
    /// `AES_init_ctx`. Panics if `key` is shorter than `4 * NK` bytes.
    pub fn new(key: &[u8]) -> Self {
        Self::with_iv(key, &[0; BLOCKLEN])
    }
    /// `AES_init_ctx_iv`.
    pub fn with_iv(key: &[u8], iv: &Block) -> Self {
        const { assert!(NK == 4 || NK == 6 || NK == 8) };
        let mut round_key = [0; 240];
        key_expansion::<NK>(&mut round_key, key);
        Aes { round_key, iv: *iv }
    }
    fn rk(&self) -> &[u8] {
        &self.round_key[..key_exp_size(NK)]
    }
    pub fn ecb_encrypt(&self, buf: &mut Block) {
        ecb_encrypt::<NK>(self.rk(), buf);
    }
    pub fn ecb_decrypt(&self, buf: &mut Block) {
        ecb_decrypt::<NK>(self.rk(), buf);
    }
    pub fn cbc_encrypt(&mut self, buf: &mut [u8]) {
        cbc_encrypt::<NK>(&self.round_key[..key_exp_size(NK)], &mut self.iv, buf);
    }
    pub fn cbc_decrypt(&mut self, buf: &mut [u8]) {
        cbc_decrypt::<NK>(&self.round_key[..key_exp_size(NK)], &mut self.iv, buf);
    }
    pub fn ctr_xcrypt(&mut self, buf: &mut [u8]) {
        ctr_xcrypt::<NK>(&self.round_key[..key_exp_size(NK)], &mut self.iv, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn fips197_appendix_c() {
        let pt: Block = hex("00112233445566778899aabbccddeeff").try_into().unwrap();
        for (key, ct) in [
            (
                "000102030405060708090a0b0c0d0e0f",
                "69c4e0d86a7b0430d8cdb78070b4c55a",
            ),
            (
                "000102030405060708090a0b0c0d0e0f1011121314151617",
                "dda97ca4864cdfe06eaf70a0ec0d7191",
            ),
            (
                "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
                "8ea2b7ca516745bfeafc49904b496089",
            ),
        ] {
            let k = hex(key);
            let mut b = pt;
            match k.len() {
                16 => Aes128::new(&k).ecb_encrypt(&mut b),
                24 => Aes192::new(&k).ecb_encrypt(&mut b),
                _ => Aes256::new(&k).ecb_encrypt(&mut b),
            }
            assert_eq!(b.to_vec(), hex(ct));
            match k.len() {
                16 => Aes128::new(&k).ecb_decrypt(&mut b),
                24 => Aes192::new(&k).ecb_decrypt(&mut b),
                _ => Aes256::new(&k).ecb_decrypt(&mut b),
            }
            assert_eq!(b, pt);
        }
    }
}
