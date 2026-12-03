/* Runs every case through C jsmn and the Rust port, in all four build
 * configurations, and compares return value, parser state and every token.
 * Each case is parsed several ways: counting mode (tokens == NULL), with a
 * random-sized token buffer (to hit NOMEM), with a nominal length larger than
 * the data (to stop at NUL), and incrementally in random chunks. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define JSMN_HEADER
#include "jsmn.h" /* only for jsmn_parser */
#undef JSMN_HEADER

typedef struct { int type, start, end, size; } tok4;
typedef struct { int type, start, end, size, parent; } tok5;

#define DECL(v, T)                                                             \
  int c_parse_##v(jsmn_parser *, const char *, size_t, T *, unsigned);        \
  int jsmn_parse__##v(jsmn_parser *, const char *, size_t, T *, unsigned);
DECL(default, tok4)
DECL(strict, tok4)
DECL(links, tok5)
DECL(strict_links, tok5)

static uint64_t rng;
static uint32_t rnd(void) {
  rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17;
  return (uint32_t)(rng >> 11);
}

static long diffs, runs;

#define CHECK(v, T)                                                            \
  static void check_##v(const char *js, size_t n, size_t len) {               \
    enum { MAXT = 256 };                                                       \
    T a[MAXT], b[MAXT];                                                        \
    unsigned ntok = rnd() % 3 == 0 ? rnd() % 8 : MAXT;                         \
    int null_tokens = rnd() % 5 == 0;                                          \
    jsmn_parser pa = {0, 0, -1}, pb = {0, 0, -1};                              \
    memset(a, 0x5a, sizeof a); memset(b, 0x5a, sizeof b);                      \
    size_t fed = 0;                                                            \
    int chunks = rnd() % 3 == 0;                                               \
    for (;;) {                                                                 \
      size_t upto = chunks && fed < len ? fed + 1 + rnd() % 8 : len;           \
      if (upto > len) upto = len;                                              \
      int ra = c_parse_##v(&pa, js, upto, null_tokens ? NULL : a, ntok);       \
      int rb = jsmn_parse__##v(&pb, js, upto, null_tokens ? NULL : b, ntok);   \
      runs++;                                                                  \
      if (ra != rb || memcmp(&pa, &pb, sizeof pa) ||                           \
          memcmp(a, b, sizeof a)) {                                            \
        if (diffs++ < 5) {                                                     \
          printf("DIFF %s n=%zu len=%zu upto=%zu ntok=%u null=%d C=%d R=%d "   \
                 "pos %u/%u next %u/%u sup %d/%d input=",                      \
                 #v, n, len, upto, ntok, null_tokens, ra, rb, pa.pos, pb.pos,  \
                 pa.toknext, pb.toknext, pa.toksuper, pb.toksuper);            \
          for (size_t i = 0; i < n; i++) printf("%02x", (unsigned char)js[i]); \
          printf("\n");                                                        \
        }                                                                      \
        return;                                                                \
      }                                                                        \
      fed = upto;                                                              \
      if (!chunks || ra != JSMN_ERROR_PART || fed >= len) return;              \
    }                                                                          \
  }
CHECK(default, tok4)
CHECK(strict, tok4)
CHECK(links, tok5)
CHECK(strict_links, tok5)

int main(int argc, char **argv) {
  FILE *f = fopen(argv[1], "rb");
  rng = 0x9E3779B97F4A7C15ull ^ (uint64_t)atoll(argc > 2 ? argv[2] : "1");
  long cases = 0;
  uint32_t n;
  static char buf[1 << 16];
  while (fread(&n, 4, 1, f) == 1) {
    if (n + 1 > sizeof buf || fread(buf, 1, n, f) != n) return 2;
    buf[n] = 0;
    /* Nominal length: exact, shorter, or past the end (reads stop at NUL). */
    size_t len = n;
    unsigned k = rnd() % 6;
    if (k == 0 && n) len = rnd() % n;
    if (k == 1) len = n + 1 + rnd() % 4;
    check_default(buf, n, len);
    check_strict(buf, n, len);
    check_links(buf, n, len);
    check_strict_links(buf, n, len);
    cases++;
  }
  printf("cases=%ld parse_calls=%ld diffs=%ld\n", cases, runs, diffs);
  return diffs != 0;
}
