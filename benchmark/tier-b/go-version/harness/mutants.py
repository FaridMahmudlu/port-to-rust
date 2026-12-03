"""Plausible porting bugs for the mutation check: (name, file, old, new)."""
MUTANTS = [
    ("sort.Stable replaced by Rust's (also stable) sort_by",
     "rust/src/lib.rs",
     "pub fn sort_constraints(cs: &mut [Constraint]) {\n    go_stable(cs, constraint_less);",
     "pub fn sort_constraints(cs: &mut [Constraint]) {\n    cs.sort_by(|a, b| if constraint_less(a, b) { Ordering::Less } else if constraint_less(b, a) { Ordering::Greater } else { Ordering::Equal });"),
    ("Go's \\s written as the regex crate's ASCII \\s (which also matches \\v)",
     "rust/src/lib.rs",
     'let s = r"[\\t\\n\\x0C\\r ]";',
     'let s = r"\\s";'),
]
