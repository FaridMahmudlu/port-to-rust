"""Plausible porting bugs for the mutation check: (name, file, old, new)."""
MUTANTS = [
    ("CTR counter as a 64-bit big-endian increment of the low half (no carry into the high half)",
     "rust/src/lib.rs",
     "*iv = u128::from_be_bytes(*iv).wrapping_add(1).to_be_bytes();",
     "let lo = u64::from_be_bytes(iv[8..].try_into().unwrap()).wrapping_add(1); iv[8..].copy_from_slice(&lo.to_be_bytes());"),
    ("CBC length rounded down to whole blocks (C rounds up and processes the partial block)",
     "rust-ffi/src/lib.rs",
     "length.div_ceil(BLOCKLEN) * BLOCKLEN",
     "length / BLOCKLEN * BLOCKLEN"),
    ("CTR counter incremented little-endian",
     "rust/src/lib.rs",
     "*iv = u128::from_be_bytes(*iv).wrapping_add(1).to_be_bytes();",
     "*iv = u128::from_le_bytes(*iv).wrapping_add(1).to_le_bytes();"),
]
