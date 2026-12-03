"""Plausible porting mistakes for the mutation check: (name, file, old, new)."""

MUTANTS = [
    ("re-entering quoted mode does not mark an escaped quote (\"\" stays doubled)",
     "rust/src/lib.rs",
     "let escaped = if ls & STATUS_QUOTED_FIELD != 0 {",
     "let escaped = if ls & STATUS_QUOTED_FIELD != 0 && ls < 0 {"),
    ("CR inside quotes not remembered: a quoted CRLF counts as two lines",
     "rust/src/lib.rs",
     "ls |= STATUS_LAST_CHAR_WAS_CR;\n                        st.lines += 1;",
     "st.lines += 1;"),
    ("a pending CR not cleared by other quoted chars (CR x LF counts one line)",
     "rust/src/lib.rs",
     "ls &= !STATUS_LAST_CHAR_WAS_CR;\n                        while pos < len {",
     "while pos < len {"),
    ("firstField not cleared at a separator (',\\n' becomes an empty record)",
     "rust/src/lib.rs",
     "                        st.first_field = false;\n",
     ""),
    ("comment character honoured at the start of any field, not only of a record",
     "rust/src/lib.rs",
     "&& (ls == STATUS_RESET || ls == STATUS_LAST_CHAR_WAS_CR)",
     "&& (ls & (STATUS_DATA_FIELD | STATUS_QUOTED_FIELD) == 0)"),
]
