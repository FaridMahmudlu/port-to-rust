//! Benchmark: same inputs and loop shape as harness/go-bench/main.go.
use humanize as h;
use std::hint::black_box;
use std::time::Instant;

fn bench(name: &str, mut f: impl FnMut(usize) -> usize) {
    const N: usize = 2_000_000;
    let mut sink = 0usize;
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
    let sizes: [u64; 8] = [0, 9, 999, 1000, 82_854_982, 1 << 40, u64::MAX, 123_456_789];
    let strs: [&[u8]; 6] = [
        b"42 MB",
        b"1.5 GiB",
        b"82,854,982",
        b"10 kib",
        b"7 EB",
        b"0.5 tb",
    ];
    let floats = [834_142.32, 0.000_123, 1e21, -2.5, 123_456.789, 3.0];
    let sis: [&[u8]; 4] = [
        b"2.2345 pF",
        b"1 MB",
        "47 kΩ".as_bytes(),
        "3.3µF".as_bytes(),
    ];
    bench("Bytes", |i| h::bytes(sizes[i % 8]).len());
    bench("IBytes", |i| h::ibytes(sizes[i % 8]).len());
    bench("ParseBytes", |i| {
        h::parse_bytes(strs[i % 6]).map_or(0, |v| (v & 1) as usize)
    });
    bench("Comma", |i| h::comma(i as i64 * 7919).len());
    bench("Commaf", |i| h::commaf(floats[i % 6]).len());
    bench("Ftoa", |i| h::ftoa(floats[i % 6]).len());
    bench("SI", |i| h::si(floats[i % 6], b"B").len());
    bench("ParseSI", |i| {
        h::parse_si(sis[i % 4]).map_or(0, |(v, _)| v as usize)
    });
    bench("FormatFloat", |i| {
        h::format_float(b"#,###.##", floats[i % 6]).map_or(0, |s| s.len())
    });
    bench("Ordinal", |i| h::ordinal(i as i64).len());
}
