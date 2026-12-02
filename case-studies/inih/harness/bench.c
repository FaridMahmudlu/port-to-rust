/* Throughput benchmark: parses a generated ~8 MB INI document 20 times.
   Link with ini.c or with the Rust inih-ffi staticlib. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include "ini.h"

static long events, bytes;
static int handler(void* u, const char* s, const char* n, const char* v) {
    (void)u; events++; bytes += (long)strlen(s) + (long)strlen(n) + (long)strlen(v); return 1;
}

int main(void) {
    size_t cap = 9u << 20, len = 0;
    char* doc = malloc(cap);
    int i, r;
    for (i = 0; len < (8u << 20); i++) {
        if (i % 20 == 0) len += (size_t)sprintf(doc + len, "[section_%d]\n; comment line %d\n", i, i);
        len += (size_t)sprintf(doc + len, "key_%d = value number %d ; inline\n  continued %d\n", i, i * 7, i);
    }
    struct timespec a, b;
    double best = 1e9;
    for (r = 0; r < 20; r++) {
        clock_gettime(CLOCK_MONOTONIC, &a);
        if (ini_parse_string_length(doc, len, handler, NULL) != 0) return 1;
        clock_gettime(CLOCK_MONOTONIC, &b);
        double t = (double)(b.tv_sec - a.tv_sec) + (double)(b.tv_nsec - a.tv_nsec) / 1e9;
        if (t < best) best = t;
    }
    printf("%.1f MB/s (best of 20, %.2f MB, %ld events/run, checksum %ld)\n",
           (double)len / 1e6 / best, (double)len / 1e6, events / 20, bytes / 20);
    free(doc);
    return 0;
}
