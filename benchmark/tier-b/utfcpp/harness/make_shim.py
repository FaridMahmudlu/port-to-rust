"""Build the strangler shim: a copy of utfcpp's headers in which the bodies of
the checked API call the Rust port (through harness/rust_ffi.h). Signatures,
classes (exceptions, utf8::iterator), overloads and the unchecked API stay as
upstream wrote them, so the original tests compile without changes.

Usage: python3 make_shim.py UTFCPP_SRC OUT_DIR"""
import pathlib
import re
import shutil
import sys

src, out = pathlib.Path(sys.argv[1]) / "source", pathlib.Path(sys.argv[2])
if out.exists():
    shutil.rmtree(out)
shutil.copytree(src, out)
shutil.copy(pathlib.Path(__file__).with_name("rust_ffi.h"), out / "utf8" / "rust_ffi.h")

RAISE = """
    namespace rs {
        inline void raise(utf_rs_err e) {
            switch (e.kind) {
                case 1: throw invalid_code_point(e.payload);
                case 2: throw invalid_utf8(static_cast<utfchar8_t>(e.payload));
                case 3: throw invalid_utf16(static_cast<utfchar16_t>(e.payload));
                case 4: throw not_enough_room();
                default: break;
            }
        }
    }
"""

# (file, signature regex, new body). Each signature must match exactly once.
BODIES = [
    ("core.h", r"octet_iterator find_invalid\(octet_iterator start, octet_iterator end\)",
     "std::vector<uint8_t> v = rs::collect8(start, end);\n"
     "return rs::moved(start, u8_find_invalid(v.data(), v.size()));"),
    ("core.h", r"inline word_iterator find_invalid16\(word_iterator start, word_iterator end\)",
     "std::vector<uint16_t> v = rs::collect16(start, end);\n"
     "return rs::moved(start, u16_find_invalid(v.data(), v.size()));"),
    ("core.h", r"inline bool starts_with_bom \(octet_iterator it, octet_iterator end\)",
     "std::vector<uint8_t> v = rs::collect8(it, end);\n"
     "return u8_starts_with_bom(v.data(), v.size()) != 0;"),
    ("checked.h", r"octet_iterator append\(utfchar32_t cp, octet_iterator result\)",
     "uint8_t b[4]; size_t n = 0;\nutf_rs_err e = u8_append(cp, b, &n);\nrs::raise(e);\n"
     "for (size_t i = 0; i < n; ++i) *(result++) = b[i];\nreturn result;"),
    ("checked.h", r"word_iterator append16\(utfchar32_t cp, word_iterator result\)",
     "uint16_t w[2]; size_t n = 0;\nutf_rs_err e = u16_append(cp, w, &n);\nrs::raise(e);\n"
     "for (size_t i = 0; i < n; ++i) *(result++) = w[i];\nreturn result;"),
    ("checked.h", r"output_iterator replace_invalid\(octet_iterator start, octet_iterator end, output_iterator out, utfchar32_t replacement\)",
     "std::vector<uint8_t> v = rs::collect8(start, end);\nutf_rs_buf b;\n"
     "utf_rs_err e = u8_replace_invalid(v.data(), v.size(), replacement, &b);\n"
     "out = rs::emit<uint8_t>(b, out);\nrs::raise(e);\nreturn out;"),
    ("checked.h", r"output_iterator replace_invalid16\(word_iterator start, word_iterator end, output_iterator out, utfchar32_t replacement\)",
     "std::vector<uint16_t> v = rs::collect16(start, end);\nutf_rs_buf b;\n"
     "utf_rs_err e = u16_replace_invalid(v.data(), v.size(), replacement, &b);\n"
     "out = rs::emit<uint16_t>(b, out);\nrs::raise(e);\nreturn out;"),
    ("checked.h", r"utfchar32_t next\(octet_iterator& it, octet_iterator end\)",
     "std::vector<uint8_t> v = rs::collect8(it, end);\nsize_t pos = 0; uint32_t cp = 0;\n"
     "utf_rs_err e = u8_next(v.data(), v.size(), &pos, &cp);\nit = rs::moved(it, pos);\nrs::raise(e);\nreturn cp;"),
    ("checked.h", r"utfchar32_t next16\(word_iterator& it, word_iterator end\)",
     "std::vector<uint16_t> v = rs::collect16(it, end);\nsize_t pos = 0; uint32_t cp = 0;\n"
     "utf_rs_err e = u16_next(v.data(), v.size(), &pos, &cp);\nit = rs::moved(it, pos);\nrs::raise(e);\nreturn cp;"),
    ("checked.h", r"utfchar32_t prior\(octet_iterator& it, octet_iterator start\)",
     "std::vector<uint8_t> v = rs::collect8(start, it);\nsize_t pos = v.size(); uint32_t cp = 0;\n"
     "utf_rs_err e = u8_prior(v.data(), v.size(), &pos, &cp);\nit = rs::moved(start, pos);\nrs::raise(e);\nreturn cp;"),
    ("checked.h", r"utfchar32_t prior16\(word_iterator& it, word_iterator start\)",
     "std::vector<uint16_t> v = rs::collect16(start, it);\nsize_t pos = v.size(); uint32_t cp = 0;\n"
     "utf_rs_err e = u16_prior(v.data(), v.size(), &pos, &cp);\nit = rs::moved(start, pos);\nrs::raise(e);\nreturn cp;"),
    ("checked.h", r"void advance \(octet_iterator& it, distance_type n, octet_iterator end\)",
     "const bool back = n < distance_type(0);\n"
     "std::vector<uint8_t> v = back ? rs::collect8(end, it) : rs::collect8(it, end);\n"
     "size_t pos = back ? v.size() : 0;\n"
     "utf_rs_err e = u8_advance(v.data(), v.size(), &pos, static_cast<ptrdiff_t>(n));\n"
     "it = back ? rs::moved(end, pos) : rs::moved(it, pos);\nrs::raise(e);"),
    ("checked.h", r"void advance16 \(word_iterator& it, distance_type n, word_iterator end\)",
     "const bool back = n < distance_type(0);\n"
     "std::vector<uint16_t> v = back ? rs::collect16(end, it) : rs::collect16(it, end);\n"
     "size_t pos = back ? v.size() : 0;\n"
     "utf_rs_err e = u16_advance(v.data(), v.size(), &pos, static_cast<ptrdiff_t>(n));\n"
     "it = back ? rs::moved(end, pos) : rs::moved(it, pos);\nrs::raise(e);"),
    ("checked.h", r"distance \(octet_iterator first, octet_iterator last\)",
     "std::vector<uint8_t> v = rs::collect8(first, last);\nptrdiff_t d = 0;\n"
     "rs::raise(u8_distance(v.data(), v.size(), &d));\n"
     "return static_cast<typename std::iterator_traits<octet_iterator>::difference_type>(d);"),
    ("checked.h", r"distance16 \(word_iterator first, word_iterator last\)",
     "std::vector<uint16_t> v = rs::collect16(first, last);\nptrdiff_t d = 0;\n"
     "rs::raise(u16_distance(v.data(), v.size(), &d));\n"
     "return static_cast<typename std::iterator_traits<word_iterator>::difference_type>(d);"),
    ("checked.h", r"octet_iterator utf16to8 \(u16bit_iterator start, u16bit_iterator end, octet_iterator result\)",
     "std::vector<uint16_t> v = rs::collect16(start, end);\nutf_rs_buf b;\n"
     "utf_rs_err e = u16_to_u8(v.data(), v.size(), &b);\nresult = rs::emit<uint8_t>(b, result);\nrs::raise(e);\nreturn result;"),
    ("checked.h", r"u16bit_iterator utf8to16 \(octet_iterator start, octet_iterator end, u16bit_iterator result\)",
     "std::vector<uint8_t> v = rs::collect8(start, end);\nutf_rs_buf b;\n"
     "utf_rs_err e = u8_to_u16(v.data(), v.size(), &b);\nresult = rs::emit<uint16_t>(b, result);\nrs::raise(e);\nreturn result;"),
    ("checked.h", r"octet_iterator utf32to8 \(u32bit_iterator start, u32bit_iterator end, octet_iterator result\)",
     "std::vector<uint32_t> v = rs::collect32(start, end);\nutf_rs_buf b;\n"
     "utf_rs_err e = u32_to_u8(v.data(), v.size(), &b);\nresult = rs::emit<uint8_t>(b, result);\nrs::raise(e);\nreturn result;"),
    ("checked.h", r"u32bit_iterator utf8to32 \(octet_iterator start, octet_iterator end, u32bit_iterator result\)",
     "std::vector<uint8_t> v = rs::collect8(start, end);\nutf_rs_buf b;\n"
     "utf_rs_err e = u8_to_u32(v.data(), v.size(), &b);\nresult = rs::emit<uint32_t>(b, result);\nrs::raise(e);\nreturn result;"),
]


def replace_body(text, sig, body):
    m = list(re.finditer(sig, text))
    assert len(m) == 1, f"{sig}: {len(m)} matches"
    i = text.index("{", m[0].end())
    assert text[m[0].end():i].strip() == "", f"{sig}: body does not follow"
    depth, j = 0, i
    while True:
        depth += {"{": 1, "}": -1}.get(text[j], 0)
        j += 1
        if depth == 0:
            break
    indent = " " * 8
    new = "{\n" + "\n".join(indent + line for line in body.split("\n")) + "\n    }"
    return text[:i] + new + text[j:]


files = {name: (out / "utf8" / name).read_text() for name in ("core.h", "checked.h")}
files["core.h"] = files["core.h"].replace('#include <iterator>', '#include <iterator>\n#include "rust_ffi.h"', 1)
assert '#include "rust_ffi.h"' in files["core.h"]
anchor = "class not_enough_room"
k = files["checked.h"].index(anchor)
k = files["checked.h"].index("};", k) + 2
files["checked.h"] = files["checked.h"][:k] + "\n" + RAISE + files["checked.h"][k:]
for name, sig, body in BODIES:
    files[name] = replace_body(files[name], sig, body)
for name, text in files.items():
    (out / "utf8" / name).write_text(text)
print(f"shim: {len(BODIES)} function bodies routed to Rust in {out}")
