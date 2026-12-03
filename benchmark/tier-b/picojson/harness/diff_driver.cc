// Runs each case through upstream picojson and prints one line per case:
//   default context: status, stop offset, err, serialize(), serialize(true)
//   null context:    status, stop offset, err
// with a depth limit chosen from the case index. Fields are hex. Built twice:
// with and without PICOJSON_USE_INT64. The Rust driver prints the same format.
#include "picojson.h"
#include <cstdint>
#include <cstdio>
#include <string>
#include <vector>

static void hex(const std::string &s) {
  static const char *d = "0123456789abcdef";
  std::string o;
  for (unsigned char c : s) { o.push_back(d[c >> 4]); o.push_back(d[c & 15]); }
  fputs(o.c_str(), stdout);
}

int main(int argc, char **argv) {
  FILE *f = fopen(argv[1], "rb");
  static const size_t depths[] = {100, 100, 100, 100, 0, 1, 2, 3, 5};
  uint32_t n;
  std::vector<char> buf;
  for (size_t i = 0; fread(&n, 4, 1, f) == 1; i++) {
    buf.resize(n);
    if (n && fread(buf.data(), 1, n, f) != n) return 2;
    const char *first = buf.data(), *last = buf.data() + n;
    size_t depth = depths[i % 9];
    {
      picojson::value v;
      std::string err;
      const char *stop = first;
      const char *status = "ok";
      try {
        picojson::default_parse_context ctx(&v, depth);
        stop = picojson::_parse(ctx, first, last, &err);
        if (!err.empty()) status = "err";
      } catch (std::overflow_error &) {
        status = "overflow";
      }
      printf("%s %zu ", status, (size_t)(stop - first));
      hex(err); putchar(' ');
      hex(v.serialize()); putchar(' ');
      hex(v.serialize(true)); putchar('\n');
    }
    {
      picojson::null_parse_context ctx(depth);
      std::string err;
      const char *stop = picojson::_parse(ctx, first, last, &err);
      printf("%s %zu ", err.empty() ? "ok" : "err", (size_t)(stop - first));
      hex(err); putchar('\n');
    }
  }
  return 0;
}
