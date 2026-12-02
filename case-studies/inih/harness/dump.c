/* Differential-test driver. Reads length-prefixed records from argv[1] and parses each
   with ini_parse_string_length, ini_parse_string and ini_parse_file (fgets path),
   printing every handler call with escaped bytes. Link with ini.c OR the Rust inih-ffi. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ini.h"

static void put(const char* s) {
    if (!s) { fputs("(null)", stdout); return; }
    for (; *s; s++) {
        unsigned char c = (unsigned char)*s;
        if (c >= 0x20 && c < 0x7f && c != '\\') putchar(c); else printf("\\x%02x", c);
    }
}

static int calls;
#if INI_HANDLER_LINENO
static int handler(void* user, const char* section, const char* name, const char* value, int lineno) {
    printf("  @%d ", lineno);
#else
static int handler(void* user, const char* section, const char* name, const char* value) {
    fputs("  ", stdout);
#endif
    (void)user;
    put(section); fputs(" | ", stdout); put(name); fputs(" = ", stdout); put(value); putchar('\n');
    calls++;
    /* fail every 7th call to exercise the handler-error path */
    return (calls % 7) != 0;
}

int main(int argc, char** argv) {
    FILE* in = fopen(argv[1], "rb");
    unsigned char hdr[4];
    int rec = 0;
    if (!in) return 2;
    while (fread(hdr, 1, 4, in) == 4) {
        size_t len = (size_t)hdr[0] | (size_t)hdr[1] << 8 | (size_t)hdr[2] << 16 | (size_t)hdr[3] << 24;
        char* buf = malloc(len + 1);
        FILE* tmp;
        if (!buf || fread(buf, 1, len, in) != len) return 3;
        buf[len] = '\0';
        printf("# record %d length\n", rec);
        printf("e=%d\n", ini_parse_string_length(buf, len, handler, NULL));
        printf("# record %d string\n", rec);
        printf("e=%d\n", ini_parse_string(buf, handler, NULL));
        printf("# record %d file\n", rec);
        tmp = tmpfile();
        fwrite(buf, 1, len, tmp);
        rewind(tmp);
        printf("e=%d\n", ini_parse_file(tmp, handler, NULL));
        fclose(tmp);
        free(buf);
        rec++;
    }
    fclose(in);
    return 0;
}
