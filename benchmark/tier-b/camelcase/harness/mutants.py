"""Plausible porting bugs for the mutation check: (name, file, old, new)."""
MUTANTS = [
    ("lowercasing per character: no Final_Sigma (like char::to_lowercase)",
     "rust/src/lib.rs",
     "v.push(if before && !after { 0x3c2 } else { 0x3c3 });",
     "v.push(if before && !after && false { 0x3c2 } else { 0x3c3 });"),
    ("trim() ported with Rust's char::is_whitespace (trims U+0085, keeps U+FEFF)",
     "rust/src/lib.rs",
     "let a = s.iter().position(|&c| !is_js_space(c)).unwrap_or(s.len());",
     "let a = s.iter().position(|&c| !char::from_u32(c).is_some_and(char::is_whitespace)).unwrap_or(s.len());"),
    (r"\p{Uppercase_Letter} ported as char::is_uppercase (adds Other_Uppercase, e.g. Roman numerals)",
     "rust/src/lib.rs",
     "None => in_ranges(c, &UPPERCASE_LETTER),",
     "None => char::from_u32(c).is_some_and(char::is_uppercase),"),
    (r"\p{Decimal_Number} ported as an ASCII digit test",
     "rust/src/lib.rs",
     "None => in_ranges(c, &DECIMAL_NUMBER),",
     "None => false,"),
    ("separator run matched atomically (no backtracking onto a trailing '_')",
     "rust/src/lib.rs",
     """        for k in (1..=run).rev() {
            let j = i + k;
            if j == s.len() {
                matched = Some((j, None));
                break;
            }
            if is_ident(s[j]) {
                matched = Some((j + 1, Some(s[j])));""",
     """        for k in [run] {
            let j = i + k;
            if j == s.len() {
                matched = Some((j, None));
                break;
            }
            if is_ident(s[j]) {
                matched = Some((j + 1, Some(s[j])));"""),
]
