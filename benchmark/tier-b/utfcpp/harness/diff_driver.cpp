// Calls every checked-API function on generated inputs and prints the results,
// including exceptions (type, payload) and where iterators ended up.
// Compiled twice: against upstream headers and against the shim (Rust); the two
// outputs must be byte-identical. Input: 4-byte LE length + bytes per case.
#include "utf8.h"
#include <cstdint>
#include <cstdio>
#include <string>
#include <vector>

static std::string R;
static void put(const char *fmt, unsigned long long v) { char b[64]; snprintf(b, sizeof b, fmt, v); R += b; }

template <typename F> static void guard(F f) {
  try { f(); R += "|ok"; }
  catch (utf8::invalid_code_point &e) { put("|icp%llx", e.code_point()); }
  catch (utf8::invalid_utf8 &e) { put("|iu8%llx", e.utf8_octet()); }
  catch (utf8::invalid_utf16 &e) { put("|iu16%llx", e.utf16_word()); }
  catch (utf8::not_enough_room &) { R += "|ner"; }
}
template <typename V> static void dump(const V &v) { for (auto x : v) put(".%llx", (unsigned long long)(uint32_t)x); }

int main(int, char **argv) {
  FILE *f = fopen(argv[1], "rb");
  uint32_t n;
  std::vector<unsigned char> buf;
  uint32_t lcg = 12345;
  auto rnd = [&] { lcg = lcg * 1103515245u + 12345u; return lcg >> 8; };
  while (fread(&n, 4, 1, f) == 1) {
    buf.resize(n);
    if (n && fread(buf.data(), 1, n, f) != n) return 2;
    R.clear();
    std::string s(buf.begin(), buf.end());
    const char *b = s.data(), *e = s.data() + s.size();
    // Words and code points built from the same bytes.
    std::vector<uint16_t> w;
    for (size_t i = 0; i + 1 < s.size(); i += 2) w.push_back(uint16_t(buf[i] | buf[i + 1] << 8));
    if (s.size() % 3 == 1) w.push_back(0xd800 | (rnd() & 0x7ff));
    std::vector<uint32_t> cps;
    for (size_t i = 0; i + 2 < s.size(); i += 3) cps.push_back((buf[i] | buf[i + 1] << 8 | buf[i + 2] << 16) % 0x120000);
    uint32_t repl = rnd() % 5 == 0 ? (rnd() % 3 == 0 ? 0xd800 + rnd() % 0x800 : rnd() % 0x110000) : 0xfffd;

    put("fi%llx", (unsigned long long)(utf8::find_invalid(b, e) - b));
    put(" fi16%llx", (unsigned long long)(utf8::find_invalid16(w.begin(), w.end()) - w.begin()));
    put(" bom%llx", utf8::starts_with_bom(b, e));
    { std::string o; guard([&] { utf8::replace_invalid(b, e, std::back_inserter(o), repl); }); R += " ri"; dump(o); }
    { std::vector<uint16_t> o; guard([&] { utf8::replace_invalid16(w.begin(), w.end(), std::back_inserter(o), repl); }); R += " ri16"; dump(o); }
    { const char *it = b; R += " next"; for (int k = 0; k < 64; k++) { uint32_t c = 0; bool stop = false;
        try { c = utf8::next(it, e); put(".%llx", c); } catch (...) { stop = true; }
        if (stop) { guard([&] { utf8::next(it, e); }); break; } }
      put("@%llx", (unsigned long long)(it - b)); }
    { auto it = w.begin(); R += " next16"; for (int k = 0; k < 64; k++) { bool stop = false;
        try { put(".%llx", utf8::next16(it, w.end())); } catch (...) { stop = true; }
        if (stop) { guard([&] { utf8::next16(it, w.end()); }); break; } }
      put("@%llx", (unsigned long long)(it - w.begin())); }
    { const char *it = e; R += " prior"; for (int k = 0; k < 64; k++) { bool stop = false;
        try { put(".%llx", utf8::prior(it, b)); } catch (...) { stop = true; }
        if (stop) { const char *j = it; guard([&] { utf8::prior(j, b); }); put("@%llx", (unsigned long long)(j - b)); break; } }
      put("@%llx", (unsigned long long)(it - b)); }
    { auto it = w.end(); R += " prior16"; for (int k = 0; k < 64; k++) { bool stop = false;
        try { put(".%llx", utf8::prior16(it, w.begin())); } catch (...) { stop = true; }
        if (stop) { auto j = it; guard([&] { utf8::prior16(j, w.begin()); }); put("@%llx", (unsigned long long)(j - w.begin())); break; } }
      put("@%llx", (unsigned long long)(it - w.begin())); }
    { const char *it = b + (s.empty() ? 0 : rnd() % (s.size() + 1)); int k = int(rnd() % 7) - 3;
      R += " adv"; guard([&] { if (k < 0) utf8::advance(it, k, b); else utf8::advance(it, k, e); }); put("@%llx", (unsigned long long)(it - b)); }
    { auto it = w.begin() + (w.empty() ? 0 : rnd() % (w.size() + 1)); int k = int(rnd() % 7) - 3;
      R += " adv16"; guard([&] { if (k < 0) utf8::advance16(it, k, w.begin()); else utf8::advance16(it, k, w.end()); }); put("@%llx", (unsigned long long)(it - w.begin())); }
    { long d = -1; R += " dist"; guard([&] { d = (long)utf8::distance(b, e); }); put("=%llx", (unsigned long long)d); }
    { long d = -1; R += " dist16"; guard([&] { d = (long)utf8::distance16(w.begin(), w.end()); }); put("=%llx", (unsigned long long)d); }
    { std::vector<uint16_t> o; R += " u8to16"; guard([&] { utf8::utf8to16(b, e, std::back_inserter(o)); }); dump(o); }
    { std::vector<uint32_t> o; R += " u8to32"; guard([&] { utf8::utf8to32(b, e, std::back_inserter(o)); }); dump(o); }
    { std::string o; R += " u16to8"; guard([&] { utf8::utf16to8(w.begin(), w.end(), std::back_inserter(o)); }); dump(o); }
    { std::string o; R += " u32to8"; guard([&] { utf8::utf32to8(cps.begin(), cps.end(), std::back_inserter(o)); }); dump(o); }
    { std::string o; uint32_t cp = cps.empty() ? 0 : cps[0]; R += " app"; guard([&] { utf8::append(cp, std::back_inserter(o)); }); dump(o); }
    { std::vector<uint16_t> o; uint32_t cp = cps.empty() ? 0 : cps.back(); R += " app16"; guard([&] { utf8::append16(cp, std::back_inserter(o)); }); dump(o); }
    { R += " iter"; try { utf8::iterator<const char *> it(b, b, e), end(e, b, e); int k = 0;
        for (; it != end && k < 64; ++it, ++k) put(".%llx", *it); R += "|ok"; } catch (...) { R += "|x"; } }
    puts(R.c_str());
  }
  return 0;
}
