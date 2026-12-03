// Declarations of the Rust C ABI (rust-ffi) and range helpers for the shim.
// Included by the generated utf8/core.h.
#ifndef UTF8_RUST_FFI_H
#define UTF8_RUST_FFI_H
#include <cstddef>
#include <cstdint>
#include <iterator>
#include <vector>

extern "C" {
struct utf_rs_err { int kind; uint32_t payload; };
struct utf_rs_buf { void *ptr; size_t len; size_t cap; };
void utf_free8(utf_rs_buf);
void utf_free16(utf_rs_buf);
void utf_free32(utf_rs_buf);
size_t u8_find_invalid(const uint8_t *, size_t);
size_t u16_find_invalid(const uint16_t *, size_t);
int u8_starts_with_bom(const uint8_t *, size_t);
utf_rs_err u8_append(uint32_t, uint8_t *, size_t *);
utf_rs_err u16_append(uint32_t, uint16_t *, size_t *);
utf_rs_err u16_to_u8(const uint16_t *, size_t, utf_rs_buf *);
utf_rs_err u8_to_u16(const uint8_t *, size_t, utf_rs_buf *);
utf_rs_err u32_to_u8(const uint32_t *, size_t, utf_rs_buf *);
utf_rs_err u8_to_u32(const uint8_t *, size_t, utf_rs_buf *);
utf_rs_err u8_replace_invalid(const uint8_t *, size_t, uint32_t, utf_rs_buf *);
utf_rs_err u16_replace_invalid(const uint16_t *, size_t, uint32_t, utf_rs_buf *);
utf_rs_err u8_next(const uint8_t *, size_t, size_t *, uint32_t *);
utf_rs_err u16_next(const uint16_t *, size_t, size_t *, uint32_t *);
utf_rs_err u8_prior(const uint8_t *, size_t, size_t *, uint32_t *);
utf_rs_err u16_prior(const uint16_t *, size_t, size_t *, uint32_t *);
utf_rs_err u8_advance(const uint8_t *, size_t, size_t *, ptrdiff_t);
utf_rs_err u16_advance(const uint16_t *, size_t, size_t *, ptrdiff_t);
utf_rs_err u8_distance(const uint8_t *, size_t, ptrdiff_t *);
utf_rs_err u16_distance(const uint16_t *, size_t, ptrdiff_t *);
}

namespace utf8 {
namespace rs {
// Copy an iterator range into a contiguous buffer, masked like utfcpp's mask8/mask16.
template <typename It> std::vector<uint8_t> collect8(It b, It e) {
  std::vector<uint8_t> v;
  for (; b != e; ++b) v.push_back(static_cast<uint8_t>(0xff & *b));
  return v;
}
template <typename It> std::vector<uint16_t> collect16(It b, It e) {
  std::vector<uint16_t> v;
  for (; b != e; ++b) v.push_back(static_cast<uint16_t>(0xffff & *b));
  return v;
}
template <typename It> std::vector<uint32_t> collect32(It b, It e) {
  std::vector<uint32_t> v;
  for (; b != e; ++b) v.push_back(static_cast<uint32_t>(*b));
  return v;
}
// Write a Rust buffer to an output iterator, then free it.
template <typename T, typename Out> Out emit(utf_rs_buf b, Out out) {
  const T *p = static_cast<const T *>(b.ptr);
  for (size_t i = 0; i < b.len; ++i) *out++ = p[i];
  if (sizeof(T) == 1) utf_free8(b); else if (sizeof(T) == 2) utf_free16(b); else utf_free32(b);
  return out;
}
template <typename It> It moved(It it, size_t n) {
  std::advance(it, static_cast<typename std::iterator_traits<It>::difference_type>(n));
  return it;
}
} // namespace rs
} // namespace utf8
#endif
