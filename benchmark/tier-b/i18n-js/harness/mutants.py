"""Plausible porting mistakes for the mutation check: (name, file, old, new)."""

MUTANTS = [
    ("format.replace('%n', ...) ported as str::replacen (no $& $' $` $$ patterns)",
     "rust/src/lib.rs",
     'let with_number = js_replace_first(&format, "%n", &formatted);',
     'let with_number = format.replacen("%n", &formatted, 1);'),
    ("halfEven decides a tie on the first dropped digit only (ignores digits after the 5)",
     "rust/src/decimal.rs",
     "(first == 5 && (more || last_odd))",
     "(first == 5 && last_odd)"),
    ("'truncate' mapped to floor instead of down (differs for negatives)",
     "rust/src/lib.rs",
     '"down" | "truncate" => Down,',
     '"down" => Down,\n        "truncate" => Floor,'),
    ("whole.replace('-', '') ported as replace-all (drops an exponent's '-')",
     "rust/src/lib.rs",
     "whole0.replacen('-', \"\", 1)",
     "whole0.replace('-', \"\")"),
    ("10 ** k trusted beyond 1e22 (libm pow is correctly rounded, V8's is not)",
     "rust/src/lib.rs",
     "if k > 22.0 {",
     "if k > 308.0 {"),
]
