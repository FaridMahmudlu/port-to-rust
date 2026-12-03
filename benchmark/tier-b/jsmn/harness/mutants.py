"""Plausible porting bugs for the mutation check: (name, file, old, new)."""
MUTANTS = [
    ("input read as a plain slice: no stop at the first NUL",
     "rust/src/lib.rs",
     "let stop = match memchr::memchr(0, visible) {",
     "let stop = match None::<usize> {"),
    ("strict mode: 'object can't be a key' checked before allocating the token",
     "rust/src/lib.rs",
     """                let Some(i) = alloc_token(p, toks) else {
                    return ERROR_NOMEM;
                };
                if p.toksuper != -1 {
                    let sup = &mut toks[p.toksuper as usize];
                    if STRICT && sup.kind() == OBJECT {
                        // An object or array can't become a key.
                        return ERROR_INVAL;
                    }""",
     """                if STRICT && p.toksuper != -1 && toks[p.toksuper as usize].kind() == OBJECT {
                    return ERROR_INVAL;
                }
                let Some(i) = alloc_token(p, toks) else {
                    return ERROR_NOMEM;
                };
                if p.toksuper != -1 {
                    let sup = &mut toks[p.toksuper as usize];"""),
    ("\\u escape requires exactly four hex digits (short escape at end is Inval, not Part)",
     "rust/src/lib.rs",
     """                    p.pos -= 1;
                }""",
     """                    if i < 4 {
                        p.pos = start;
                        return ERROR_INVAL;
                    }
                    p.pos -= 1;
                }"""),
]
