/* Speed: upstream aes.c (-O2) vs the Rust port, same buffers, best of 5. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define D(pre, k)                                                              \
  void pre##AES_init_ctx_iv__##k(uint8_t *, const uint8_t *, const uint8_t *); \
  void pre##AES_ECB_encrypt__##k(const uint8_t *, uint8_t *);                  \
  void pre##AES_CBC_encrypt_buffer__##k(uint8_t *, uint8_t *, size_t);         \
  void pre##AES_CBC_decrypt_buffer__##k(uint8_t *, uint8_t *, size_t);         \
  void pre##AES_CTR_xcrypt_buffer__##k(uint8_t *, uint8_t *, size_t);
D(c_, 128) D(, 128) D(c_, 256) D(, 256)

static double now(void) {
  struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t);
  return t.tv_sec + t.tv_nsec * 1e-9;
}
enum { N = 1 << 20 };
static uint8_t buf[N], ctx[256], key[32], iv[16];

#define RUN(label, init, call)                                                 \
  do {                                                                         \
    double best = 1e9;                                                         \
    for (int r = 0; r < 5; r++) {                                              \
      init(ctx, key, iv);                                                      \
      double t0 = now(); call; double dt = now() - t0;                         \
      if (dt < best) best = dt;                                                \
    }                                                                          \
    printf("%-26s %8.1f MB/s\n", label, N / best / 1e6);                       \
  } while (0)

#define KS(label, init, iters)                                                 \
  do {                                                                         \
    double best = 1e9;                                                         \
    for (int r = 0; r < 5; r++) {                                              \
      double t0 = now();                                                       \
      for (int i = 0; i < iters; i++) { key[0] = (uint8_t)i; init(ctx, key, iv); } \
      double dt = (now() - t0) / iters; if (dt < best) best = dt;              \
    }                                                                          \
    printf("%-26s %8.1f ns\n", label, best * 1e9);                             \
  } while (0)

int main(void) {
  for (int i = 0; i < N; i++) buf[i] = (uint8_t)(i * 31);
  for (int k = 0; k < 32; k++) key[k] = (uint8_t)k;
  for (int k = 0; k < 16; k++) iv[k] = (uint8_t)(0xf0 + k);
  RUN("C    AES-128 CBC encrypt", c_AES_init_ctx_iv__128, c_AES_CBC_encrypt_buffer__128(ctx, buf, N));
  RUN("Rust AES-128 CBC encrypt", AES_init_ctx_iv__128, AES_CBC_encrypt_buffer__128(ctx, buf, N));
  RUN("C    AES-128 CBC decrypt", c_AES_init_ctx_iv__128, c_AES_CBC_decrypt_buffer__128(ctx, buf, N));
  RUN("Rust AES-128 CBC decrypt", AES_init_ctx_iv__128, AES_CBC_decrypt_buffer__128(ctx, buf, N));
  RUN("C    AES-128 CTR", c_AES_init_ctx_iv__128, c_AES_CTR_xcrypt_buffer__128(ctx, buf, N));
  RUN("Rust AES-128 CTR", AES_init_ctx_iv__128, AES_CTR_xcrypt_buffer__128(ctx, buf, N));
  RUN("C    AES-256 CTR", c_AES_init_ctx_iv__256, c_AES_CTR_xcrypt_buffer__256(ctx, buf, N));
  RUN("Rust AES-256 CTR", AES_init_ctx_iv__256, AES_CTR_xcrypt_buffer__256(ctx, buf, N));
  KS("C    AES-256 key setup", c_AES_init_ctx_iv__256, 200000);
  KS("Rust AES-256 key setup", AES_init_ctx_iv__256, 200000);
  return 0;
}
