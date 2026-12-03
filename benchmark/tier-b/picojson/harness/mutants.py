"""Plausible porting bugs for the mutation check: (name, file, old, new)."""
MUTANTS = [
    ("objects use up depth like arrays (the 'obvious fix' of an upstream quirk)",
     "rust/src/lib.rs",
     "        // Upstream does not decrement here (objects never use up depth).\n",
     "        self.depths -= 1;\n"),
    ("numbers serialized with Rust's shortest round-trip format instead of %.17g",
     "rust/src/lib.rs",
     "    format_g17(n)\n}",
     "    format!(\"{n:?}\")\n}"),
    ("DEL (0x7f) not escaped in strings",
     "rust/src/lib.rs",
     "c if c < 0x20 || c == 0x7f => {",
     "c if c < 0x20 => {"),
    ("error context drops bytes >= 0x80 (signed char reading of `ch >= ' '`)",
     "rust/src/lib.rs",
     "} else if ch >= i32::from(b' ') {",
     "} else if (32..128).contains(&ch) {"),
]
