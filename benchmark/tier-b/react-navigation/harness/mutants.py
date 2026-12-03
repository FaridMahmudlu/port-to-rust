"""Plausible porting mistakes for the mutation check: (name, file, old, new)."""

MUTANTS = [
    ("trim() ported with Rust's White_Space (trims U+0085, keeps U+FEFF)",
     "rust/src/query.rs",
     "matches!(c, 0x09..=0x0D | 0x20 | 0xA0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF)",
     "char::from_u32(u32::from(c)).is_some_and(char::is_whitespace)"),
    ("decodeURIComponent made lenient (from_utf8_lossy: overlong and surrogate bytes become U+FFFD)",
     "rust/src/query.rs",
     "if !push_utf8(&mut out, &octets) {\n            return None;\n        }",
     "out.extend(String::from_utf8_lossy(&octets).encode_utf16());"),
    ("partial decode dropped: on URIError the whole value is kept as written",
     "rust/src/query.rs",
     "if let Some(d) = decode_uri_component(value) {\n        return d;\n    }",
     "if let Some(d) = decode_uri_component(value) {\n        return d;\n    }\n    if !value.is_empty() {\n        return value.to_vec();\n    }"),
    ("stringify writes an empty array like null (the bare key)",
     "rust/src/query.rs",
     "if items.is_empty() {\n                    continue;\n                }",
     "if items.is_empty() {\n                    parts.push(encode(key)?);\n                    continue;\n                }"),
    ("escape tracking ignored for ')': a '\\)' closes the param's regex",
     "rust/src/pattern.rs",
     "} else if is(ch, b')') && !is_escaped && !is_in_char_class {",
     "} else if is(ch, b')') && !is_in_char_class {"),
]
