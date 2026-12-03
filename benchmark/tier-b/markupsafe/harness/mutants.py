"""Plausible porting bugs for the mutation check: (name, file, old, new)."""
MUTANTS = [
    ("striptags collapses with Rust's char::is_whitespace (misses U+001C..U+001F)",
     "rust/src/lib.rs",
     ".split(|&c| is_py_space(c.into()))",
     ".split(|&c| char::from_u32(c.into()).is_some_and(char::is_whitespace))"),
    ("an unclosed comment is treated like a tag (ends at the next '>')",
     "rust/src/lib.rs",
     """                Some(e) => e + 3,
                None => break,""",
     """                Some(e) => e + 3,
                None => match find(value, start, b">") {
                    Some(e) => e + 1,
                    None => break,
                },"""),
    ("comment end searched right after '<!' (so '<!-->' closes itself)",
     "rust/src/lib.rs",
     "find(value, start + 4, b\"-->\")",
     "find(value, start + 2, b\"-->\")"),
    ("apostrophe escaped as &#x27; (html.escape's spelling)",
     "rust/src/lib.rs",
     '0x27 => b"&#39;",',
     '0x27 => b"&#x27;",'),
]
