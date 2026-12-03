"""Plausible porting bugs for the mutation check: (name, file, old, new)."""
MUTANTS = [
    ("negative n treated like None (n cast to an unsigned length)",
     "rust/src/lib.rs",
     "let end = n.map_or(len, |n| n.min(len));",
     "let end = n.map_or(len, |n| (n as u64).min(len as u64) as i64);"),
    ("skin-tone modifier absorbed after any base, not only emoji",
     "rust/src/lib.rs",
     """                && last_measured_ucs >= 0
                && in_set(last_measured_ucs as u32, &EMOJI_ZWJ)""",
     """                && last_measured_ucs >= 0"""),
    ("ZWJ consumes only itself (the joined character is measured)",
     "rust/src/lib.rs",
     """                last_measured_w = 0;
                prev_was_virama = false;
                idx += 2;""",
     """                last_measured_w = 0;
                prev_was_virama = false;
                idx += 1;"""),
    ("spacing mark (Mc) widens a cluster even with no base before it",
     "rust/src/lib.rs",
     "} else if last_measured_idx >= 0 && bisearch(ucs, &CATEGORY_MC) {",
     "} else if bisearch(ucs, &CATEGORY_MC) {"),
]
