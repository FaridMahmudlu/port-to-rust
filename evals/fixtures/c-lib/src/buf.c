#include <stdlib.h>
#include <string.h>
#include "buf.h"

buf_t *buf_new(void) {
    buf_t *b = calloc(1, sizeof(buf_t));
    return b;
}

int buf_push(buf_t *b, const char *s) {
    size_t n = strlen(s);
    if (b->len + n + 1 > b->cap) {
        size_t cap = b->cap ? b->cap * 2 : 16;
        while (cap < b->len + n + 1) cap *= 2;
        char *p = realloc(b->data, cap);
        if (!p) return -1;
        b->data = p;
        b->cap = cap;
    }
    memcpy(b->data + b->len, s, n + 1);
    b->len += n;
    return 0;
}

void buf_free(buf_t *b) {
    if (!b) return;
    free(b->data);
    free(b);
}
