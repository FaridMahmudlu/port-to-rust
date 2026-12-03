// Speed: upstream picojson parse / serialize / prettify on one document, best of 5.
#include "picojson.h"
#include <chrono>
#include <cstdio>
#include <fstream>
#include <sstream>

template <typename F> static double best(int iters, F f) {
  double b = 1e18;
  for (int r = 0; r < 5; r++) {
    auto t0 = std::chrono::steady_clock::now();
    for (int i = 0; i < iters; i++) f();
    double ns = std::chrono::duration<double, std::nano>(std::chrono::steady_clock::now() - t0).count() / iters;
    if (ns < b) b = ns;
  }
  return b;
}

int main(int, char **argv) {
  std::ifstream in(argv[1], std::ios::binary);
  std::stringstream ss;
  ss << in.rdbuf();
  std::string doc = ss.str();
  picojson::value v;
  size_t sink = 0;
  printf("parse %.0f\n", best(50, [&] { picojson::value t; std::string e = picojson::parse(t, doc); sink += e.size(); }));
  picojson::parse(v, doc);
  printf("serialize %.0f\n", best(50, [&] { sink += v.serialize().size(); }));
  printf("prettify %.0f\n", best(50, [&] { sink += v.serialize(true).size(); }));
  return sink == 42;
}
