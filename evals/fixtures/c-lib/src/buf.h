#ifndef BUF_H
#define BUF_H
#include <stddef.h>
typedef struct { char *data; size_t len; size_t cap; } buf_t;
buf_t *buf_new(void);
int buf_push(buf_t *b, const char *s);
void buf_free(buf_t *b);
#endif
