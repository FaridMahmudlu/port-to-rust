#include <stdlib.h>
#include <string.h>
#include "tok.h"
#include "buf.h"

/* strtok merges adjacent delimiters: "a,,b" has 2 tokens */
int tok_count(const char *s, const char *delims) {
    buf_t *b = buf_new();
    int n = 0;
    if (!b || buf_push(b, s) != 0) { buf_free(b); return -1; }
    for (char *t = strtok(b->data, delims); t; t = strtok(NULL, delims)) n++;
    buf_free(b);
    return n;
}

/* atoi: leading whitespace ok, trailing junk ignored, failure -> 0 */
int parse_num(const char *s) { return atoi(s); }
