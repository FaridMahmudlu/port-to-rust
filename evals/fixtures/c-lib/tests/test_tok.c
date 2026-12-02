#include <assert.h>
#include "../src/tok.h"
int main(void) {
    assert(tok_count("a,,b", ",") == 2);
    assert(parse_num("  42abc") == 42);
    assert(parse_num("x") == 0);
    return 0;
}
