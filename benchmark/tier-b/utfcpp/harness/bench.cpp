// Speed: upstream utfcpp on ~1 MB of mixed-script text with 1% damage, best of 5.
#include "utf8.h"
#include <chrono>
#include <cstdio>
#include <fstream>
#include <sstream>
#include <vector>
template <typename F> static double best(F f) {
  double b = 1e18;
  for (int r = 0; r < 5; r++) {
    auto t0 = std::chrono::steady_clock::now();
    for (int i = 0; i < 20; i++) f();
    b = std::min(b, std::chrono::duration<double, std::nano>(std::chrono::steady_clock::now() - t0).count() / 20);
  }
  return b;
}
int main(int, char **argv) {
  std::ifstream in(argv[1], std::ios::binary); std::stringstream ss; ss << in.rdbuf();
  std::string bad = ss.str();
  std::string good = utf8::replace_invalid(bad);
  std::vector<uint16_t> w; utf8::utf8to16(good.begin(), good.end(), std::back_inserter(w));
  size_t sink = 0;
  printf("is_valid %.0f\n", best([&] { sink += utf8::is_valid(good.begin(), good.end()); }));
  printf("replace_invalid %.0f\n", best([&] { std::string o; utf8::replace_invalid(bad.begin(), bad.end(), std::back_inserter(o)); sink += o.size(); }));
  printf("utf8to16 %.0f\n", best([&] { std::vector<uint16_t> o; utf8::utf8to16(good.begin(), good.end(), std::back_inserter(o)); sink += o.size(); }));
  printf("utf16to8 %.0f\n", best([&] { std::string o; utf8::utf16to8(w.begin(), w.end(), std::back_inserter(o)); sink += o.size(); }));
  printf("distance %.0f\n", best([&] { sink += utf8::distance(good.begin(), good.end()); }));
  return sink == 42;
}
