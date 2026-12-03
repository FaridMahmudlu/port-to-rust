"""Plausible porting bugs for the mutation check: (name, file, old, new)."""
MUTANTS = [
    ("next(): overlong 2-byte lead rejected before reading the trail (one decoder for both paths)",
     "rust/src/lib.rs",
     """            let t1 = step(&mut i)?;
            let cp = ((u32::from(lead) << 6) & 0x7ff) + u32::from(t1 & 0x3f);
            if lead == 0xc0 || lead == 0xc1 {
                return Err(Utf::OverlongSequence);
            }""",
     """            if lead == 0xc0 || lead == 0xc1 {
                return Err(Utf::OverlongSequence);
            }
            let t1 = step(&mut i)?;
            let cp = ((u32::from(lead) << 6) & 0x7ff) + u32::from(t1 & 0x3f);"""),
    ("prior(): iterator restored when it fails (C++ leaves it moved)",
     "rust/src/lib.rs",
     """    let mut peek = *it;
    next(&s[..end], &mut peek)
}""",
     """    let mut peek = *it;
    let r = next(&s[..end], &mut peek);
    if r.is_err() {
        *it = end;
    }
    r
}"""),
    ("replace_invalid: a truncated sequence at the end skips one byte instead of ending",
     "rust/src/lib.rs",
     """            Utf::NotEnoughRoom => {
                append(replacement, out)?;
                start = end;
            }
            Utf::InvalidLead => {
                append(replacement, out)?;
                start += 1;
            }
            Utf::IncompleteSequence""",
     """            Utf::NotEnoughRoom | Utf::InvalidLead => {
                append(replacement, out)?;
                start += 1;
            }
            Utf::IncompleteSequence"""),
    ("invalid_code_point carries the decoded code point (C++ reports 0)",
     "rust/src/lib.rs",
     "        Err(e) => (e, 0),\n    }\n}\n\n/// `internal::validate_next`",
     "        Err(e) => (e, if e == Utf::InvalidCodePoint { 0xd800 } else { 0 }),\n    }\n}\n\n/// `internal::validate_next`"),
]
