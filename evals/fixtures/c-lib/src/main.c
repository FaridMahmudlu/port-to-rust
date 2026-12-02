#include <stdio.h>
#include "tok.h"

int main(int argc, char **argv) {
    if (argc < 3) { fprintf(stderr, "usage: tok <text> <delims>\n"); return 2; }
    printf("tokens=%d\n", tok_count(argv[1], argv[2]));
    printf("num=%d\n", parse_num(argv[1]));
    return 0;
}
