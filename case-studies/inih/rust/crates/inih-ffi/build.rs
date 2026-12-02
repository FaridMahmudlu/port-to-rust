//! Translates the C build's `-D` flags (env `INIH_CFLAGS`) into a compile-time `Config`,
//! so the Rust library is configured exactly like `ini.c` would be.
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=INIH_CFLAGS");
    println!("cargo::rustc-check-cfg=cfg(ini_custom_allocator)");
    let flags = env::var("INIH_CFLAGS").unwrap_or_default();
    let mut defs = std::collections::HashMap::new();
    for tok in flags.split_whitespace() {
        if let Some(def) = tok.strip_prefix("-D") {
            let (k, v) = def.split_once('=').unwrap_or((def, "1"));
            defs.insert(k.to_owned(), v.trim_matches('"').to_owned());
        }
    }
    let num = |k: &str, d: usize| defs.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let flag = |k: &str, d: bool| {
        defs.get(k)
            .map_or(d, |v| v.parse::<i64>().unwrap_or(1) != 0)
    };
    let text = |k: &str, d: &str| defs.get(k).cloned().unwrap_or_else(|| d.to_owned());

    let use_stack = flag("INI_USE_STACK", true);
    let custom_alloc = flag("INI_CUSTOM_ALLOCATOR", false) && !use_stack;
    if custom_alloc {
        println!("cargo:rustc-cfg=ini_custom_allocator");
    }
    let line_buffer = if use_stack {
        "inih::LineBuffer::Stack".to_owned()
    } else {
        format!(
            "inih::LineBuffer::Heap {{ initial_alloc: {}, allow_realloc: {} }}",
            num("INI_INITIAL_ALLOC", 200),
            flag("INI_ALLOW_REALLOC", false)
        )
    };
    let mut out = String::new();
    let _ = writeln!(
        out,
        "pub const HANDLER_LINENO: bool = {};",
        flag("INI_HANDLER_LINENO", false)
    );
    let _ = writeln!(
        out,
        "pub fn config() -> inih::Config {{ inih::Config {{
    allow_multiline: {}, allow_bom: {}, start_comment_prefixes: {:?}.to_vec(),
    allow_inline_comments: {}, inline_comment_prefixes: {:?}.to_vec(), line_buffer: {line_buffer},
    max_line: {}, max_section: {}, max_name: {}, stop_on_first_error: {},
    call_handler_on_new_section: {}, allow_no_value: {} }} }}",
        flag("INI_ALLOW_MULTILINE", true),
        flag("INI_ALLOW_BOM", true),
        text("INI_START_COMMENT_PREFIXES", ";#").into_bytes(),
        flag("INI_ALLOW_INLINE_COMMENTS", true),
        text("INI_INLINE_COMMENT_PREFIXES", ";").into_bytes(),
        num("INI_MAX_LINE", 200),
        num("INI_MAX_SECTION", 50),
        num("INI_MAX_NAME", 50),
        flag("INI_STOP_ON_FIRST_ERROR", false),
        flag("INI_CALL_HANDLER_ON_NEW_SECTION", false),
        flag("INI_ALLOW_NO_VALUE", false),
    );
    let path = PathBuf::from(env::var("OUT_DIR").unwrap_or_default()).join("config.rs");
    if let Err(e) = fs::write(&path, out) {
        println!("cargo:warning=cannot write {}: {e}", path.display());
    }
}
