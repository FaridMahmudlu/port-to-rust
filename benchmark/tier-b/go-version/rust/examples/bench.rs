//! Benchmark: same inputs and loop shape as harness/go-bench/main.go.
use goversion as gv;
use std::hint::black_box;
use std::time::Instant;

fn bench(name: &str, mut f: impl FnMut(usize) -> i64) {
    const N: usize = 1_000_000;
    let mut sink = 0i64;
    let mut best = f64::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        for i in 0..N {
            sink = sink.wrapping_add(f(black_box(i)));
        }
        best = best.min(t.elapsed().as_nanos() as f64);
    }
    black_box(sink);
    println!("{name} {:.1}", best / N as f64);
}

fn main() {
    let strs: [&[u8]; 6] = [
        b"1.2.3",
        b"v1.2.3-beta.1+build.5",
        b"1.0.0-rc.1",
        b"10.20.30.40",
        b"2.0.0+meta",
        b"0.0.1-alpha",
    ];
    let cons: [&[u8]; 4] = [
        b">= 1.0, < 1.4",
        b"~> 1.2.3",
        b"!= 2.0.0",
        b"> 1.0.0-beta, <= 2.0",
    ];
    let vs: Vec<gv::Version> = strs
        .iter()
        .map(|s| gv::new_version(s, b"").unwrap())
        .collect();
    let cs: Vec<Vec<gv::Constraint>> = cons
        .iter()
        .map(|c| gv::new_constraint(c).unwrap())
        .collect();
    bench("NewVersion", |i| {
        gv::new_version(strs[i % 6], b"").map_or(0, |v| v.segments[0])
    });
    bench("Compare", |i| {
        i64::from(vs[i % 6].compare(&vs[(i + 1) % 6]))
    });
    bench("String", |i| vs[i % 6].to_bytes().len() as i64);
    bench("NewConstraint", |i| {
        gv::new_constraint(cons[i % 4]).map_or(0, |c| c.len() as i64)
    });
    bench("Check", |i| {
        i64::from(gv::check_all(&cs[i % 4], &vs[i % 6]))
    });
}
