//! Rust side of harness/bench.sh: same document, same operations as bench.cc.
use picojson::{parse, Value};
use std::time::Instant;

fn best(iters: u32, mut f: impl FnMut()) -> f64 {
    let mut b = f64::MAX;
    for _ in 0..5 {
        let t0 = Instant::now();
        for _ in 0..iters {
            f();
        }
        b = b.min(t0.elapsed().as_nanos() as f64 / f64::from(iters));
    }
    b
}

fn main() {
    let doc = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut sink = 0usize;
    let p = best(50, || {
        let mut t = Value::Null;
        sink += parse::<false>(&mut t, &doc).0;
    });
    println!("parse {p:.0}");
    let mut v = Value::Null;
    let _ = parse::<false>(&mut v, &doc);
    println!(
        "serialize {:.0}",
        best(50, || sink += v.serialize(false).len())
    );
    println!(
        "prettify {:.0}",
        best(50, || sink += v.serialize(true).len())
    );
    std::process::exit(i32::from(sink == 42));
}
