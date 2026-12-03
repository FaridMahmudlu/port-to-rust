//! Rust side of harness/bench.sh: same text, same operations as bench.cpp.
use std::time::Instant;

fn best(mut f: impl FnMut()) -> f64 {
    let mut b = f64::MAX;
    for _ in 0..5 {
        let t0 = Instant::now();
        for _ in 0..20 {
            f();
        }
        b = b.min(t0.elapsed().as_nanos() as f64 / 20.0);
    }
    b
}

fn main() {
    let bad = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut good = Vec::new();
    utf8cpp::replace_invalid(&bad, 0xfffd, &mut good).unwrap();
    let mut w = Vec::new();
    utf8cpp::utf8to16(&good, &mut w).unwrap();
    let mut sink = 0usize;
    println!(
        "is_valid {:.0}",
        best(|| sink += usize::from(utf8cpp::is_valid(&good)))
    );
    println!(
        "replace_invalid {:.0}",
        best(|| {
            let mut o = Vec::new();
            utf8cpp::replace_invalid(&bad, 0xfffd, &mut o).unwrap();
            sink += o.len();
        })
    );
    println!(
        "utf8to16 {:.0}",
        best(|| {
            let mut o = Vec::new();
            utf8cpp::utf8to16(&good, &mut o).unwrap();
            sink += o.len();
        })
    );
    println!(
        "utf16to8 {:.0}",
        best(|| {
            let mut o = Vec::new();
            utf8cpp::utf16to8(&w, &mut o).unwrap();
            sink += o.len();
        })
    );
    println!(
        "distance {:.0}",
        best(|| sink += utf8cpp::distance(&good).unwrap() as usize)
    );
    std::process::exit(i32::from(sink == 42));
}
