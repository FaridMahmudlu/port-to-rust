/* Differential test: upstream aes.c (compiled once per key size, symbols
 * renamed c_*) vs the Rust port, same process. Each case is a random sequence
 * of API calls on one context; after every call the whole context and the whole
 * (padded) buffer must match byte for byte.
 * Inputs include lengths that are not multiples of 16 for CBC (C rounds them
 * up), zero lengths, and IVs at the counter wrap (ff..ff). */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define FN(pre, f, k) pre##f##__##k
#define DECL(k)                                                                \
  void FN(c_, AES_init_ctx, k)(uint8_t *, const uint8_t *);                   \
  void FN(c_, AES_init_ctx_iv, k)(uint8_t *, const uint8_t *, const uint8_t *); \
  void FN(c_, AES_ctx_set_iv, k)(uint8_t *, const uint8_t *);                 \
  void FN(c_, AES_ECB_encrypt, k)(const uint8_t *, uint8_t *);                \
  void FN(c_, AES_ECB_decrypt, k)(const uint8_t *, uint8_t *);                \
  void FN(c_, AES_CBC_encrypt_buffer, k)(uint8_t *, uint8_t *, size_t);       \
  void FN(c_, AES_CBC_decrypt_buffer, k)(uint8_t *, uint8_t *, size_t);       \
  void FN(c_, AES_CTR_xcrypt_buffer, k)(uint8_t *, uint8_t *, size_t);        \
  void FN(, AES_init_ctx, k)(uint8_t *, const uint8_t *);                     \
  void FN(, AES_init_ctx_iv, k)(uint8_t *, const uint8_t *, const uint8_t *); \
  void FN(, AES_ctx_set_iv, k)(uint8_t *, const uint8_t *);                   \
  void FN(, AES_ECB_encrypt, k)(const uint8_t *, uint8_t *);                  \
  void FN(, AES_ECB_decrypt, k)(const uint8_t *, uint8_t *);                  \
  void FN(, AES_CBC_encrypt_buffer, k)(uint8_t *, uint8_t *, size_t);         \
  void FN(, AES_CBC_decrypt_buffer, k)(uint8_t *, uint8_t *, size_t);         \
  void FN(, AES_CTR_xcrypt_buffer, k)(uint8_t *, uint8_t *, size_t);
DECL(128)
DECL(192)
DECL(256)

static uint64_t rng;
static uint32_t rnd(void) {
  rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17;
  return (uint32_t)(rng >> 11);
}
static void fill(uint8_t *p, size_t n) {
  unsigned style = rnd() % 8;
  for (size_t i = 0; i < n; i++)
    p[i] = style == 0 ? 0xff : style == 1 ? 0 : (uint8_t)rnd();
  if (style == 2 && n >= 2) p[n - 1] = 0xff, p[n - 2] = 0xff; /* near a carry */
}

static long diffs, calls;

#define CASE(k, KEXP, KEYLEN)                                                  \
  static void case_##k(void) {                                                 \
    enum { CTX = KEXP + 16, MAXB = 16 * 24 };                                  \
    uint8_t ca[CTX], cb[CTX], key[KEYLEN], iv[16], ba[MAXB], bb[MAXB];         \
    fill(key, KEYLEN); fill(iv, 16);                                           \
    memset(ca, 0x77, CTX); memset(cb, 0x77, CTX);                              \
    FN(c_, AES_init_ctx_iv, k)(ca, key, iv);                                   \
    FN(, AES_init_ctx_iv, k)(cb, key, iv);                                     \
    fill(ba, MAXB); memcpy(bb, ba, MAXB);                                      \
    int ops = 1 + rnd() % 8;                                                   \
    for (int o = 0; o < ops; o++) {                                           \
      unsigned op = rnd() % 8;                                                 \
      size_t len = rnd() % 4 == 0 ? rnd() % (MAXB - 15) : 16 * (rnd() % 23);   \
      switch (op) {                                                            \
      case 0: fill(key, KEYLEN);                                               \
        FN(c_, AES_init_ctx, k)(ca, key); FN(, AES_init_ctx, k)(cb, key); break; \
      case 1: fill(iv, 16);                                                    \
        FN(c_, AES_ctx_set_iv, k)(ca, iv); FN(, AES_ctx_set_iv, k)(cb, iv); break; \
      case 2: FN(c_, AES_ECB_encrypt, k)(ca, ba); FN(, AES_ECB_encrypt, k)(cb, bb); break; \
      case 3: FN(c_, AES_ECB_decrypt, k)(ca, ba); FN(, AES_ECB_decrypt, k)(cb, bb); break; \
      case 4: FN(c_, AES_CBC_encrypt_buffer, k)(ca, ba, len);                  \
        FN(, AES_CBC_encrypt_buffer, k)(cb, bb, len); break;                   \
      case 5: FN(c_, AES_CBC_decrypt_buffer, k)(ca, ba, len);                  \
        FN(, AES_CBC_decrypt_buffer, k)(cb, bb, len); break;                   \
      default: FN(c_, AES_CTR_xcrypt_buffer, k)(ca, ba, len);                  \
        FN(, AES_CTR_xcrypt_buffer, k)(cb, bb, len); break;                    \
      }                                                                        \
      calls++;                                                                 \
      if (memcmp(ca, cb, CTX) || memcmp(ba, bb, MAXB)) {                       \
        if (diffs++ < 5) printf("DIFF AES%d op=%u len=%zu step=%d\n", k, op, len, o); \
        return;                                                                \
      }                                                                        \
    }                                                                          \
  }
CASE(128, 176, 16)
CASE(192, 208, 24)
CASE(256, 240, 32)

int main(int argc, char **argv) {
  long n = atol(argv[1]);
  rng = 0x9E3779B97F4A7C15ull ^ (uint64_t)atoll(argv[2]) * 0x2545F4914F6CDD1Dull;
  for (long i = 0; i < n; i++) { case_128(); case_192(); case_256(); }
  printf("cases=%ld api_calls=%ld diffs=%ld\n", n * 3, calls, diffs);
  return diffs != 0;
}
