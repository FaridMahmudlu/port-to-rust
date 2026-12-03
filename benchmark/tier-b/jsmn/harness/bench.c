/* Speed: C jsmn vs the Rust port on the same documents, same process.
 * Documents: a large generated JSON file (bench_doc.py), parsed into a
 * pre-sized token buffer; best of 5 rounds. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define JSMN_HEADER
#include "jsmn.h"

typedef struct { int type, start, end, size; } tok4;
typedef struct { int type, start, end, size, parent; } tok5;
int c_parse_default(jsmn_parser *, const char *, size_t, tok4 *, unsigned);
int jsmn_parse__default(jsmn_parser *, const char *, size_t, tok4 *, unsigned);
int c_parse_strict_links(jsmn_parser *, const char *, size_t, tok5 *, unsigned);
int jsmn_parse__strict_links(jsmn_parser *, const char *, size_t, tok5 *, unsigned);

static double now(void) {
  struct timespec t;
  clock_gettime(CLOCK_MONOTONIC, &t);
  return t.tv_sec + t.tv_nsec * 1e-9;
}

#define BENCH(label, fn, T, js, len, ntok, nullt)                              \
  do {                                                                         \
    double best = 1e9; int r = 0;                                              \
    for (int round = 0; round < 5; round++) {                                  \
      double t0 = now();                                                       \
      for (int k = 0; k < iters; k++) {                                        \
        jsmn_parser p = {0, 0, -1};                                            \
        r = fn(&p, js, len, nullt ? NULL : (T *)toks, ntok);                   \
      }                                                                        \
      double dt = (now() - t0) / iters;                                        \
      if (dt < best) best = dt;                                                \
    }                                                                          \
    printf("%-28s %10.1f us  %7.1f MB/s  tokens=%d\n", label, best * 1e6,      \
           len / best / 1e6, r);                                               \
  } while (0)

int main(int argc, char **argv) {
  FILE *f = fopen(argv[1], "rb");
  fseek(f, 0, SEEK_END);
  long len = ftell(f);
  rewind(f);
  char *js = malloc(len + 1);
  if (fread(js, 1, len, f) != (size_t)len) return 2;
  js[len] = 0;
  unsigned ntok = 1u << 22;
  void *toks = malloc(sizeof(tok5) * ntok);
  int iters = argc > 2 ? atoi(argv[2]) : 20;
  BENCH("C    default", c_parse_default, tok4, js, len, ntok, 0);
  BENCH("Rust default", jsmn_parse__default, tok4, js, len, ntok, 0);
  BENCH("C    strict+links", c_parse_strict_links, tok5, js, len, ntok, 0);
  BENCH("Rust strict+links", jsmn_parse__strict_links, tok5, js, len, ntok, 0);
  BENCH("C    count only", c_parse_default, tok4, js, len, ntok, 1);
  BENCH("Rust count only", jsmn_parse__default, tok4, js, len, ntok, 1);
  return 0;
}
