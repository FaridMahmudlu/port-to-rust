//! Simple throughput benchmark mirroring harness/bench.mjs (same inputs, same op count).
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let inputs = [
        "1d",
        "10h",
        "2.5 hrs",
        "-3 days",
        "100",
        "1y",
        "53 milliseconds",
        "foo",
    ];
    let nums = [100.0, 60_000.0, 3_600_000.0, -86_400_000.0, 1.5e11, 999.0];
    for _ in 0..3 {
        let t = Instant::now();
        let mut acc = 0.0;
        for i in 0..1_000_000usize {
            acc += ms::parse(black_box(inputs[i % inputs.len()]))
                .unwrap_or(0.0)
                .max(0.0);
        }
        let parse_ns = t.elapsed().as_nanos() / 1_000_000;
        let t = Instant::now();
        let mut len = 0;
        for i in 0..1_000_000usize {
            let long = i % 2 == 0;
            len += ms::format(black_box(nums[i % nums.len()]), Some(ms::Options { long }))
                .map_or(0, |s| s.len());
        }
        let format_ns = t.elapsed().as_nanos() / 1_000_000;
        println!("rust  parse: {parse_ns} ns/op   format: {format_ns} ns/op   ({acc} {len})");
    }
}
