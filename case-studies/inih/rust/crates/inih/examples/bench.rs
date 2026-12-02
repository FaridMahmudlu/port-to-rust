//! Same document and measurement as harness/bench.c, using the safe Rust API directly.
use std::fmt::Write as _;
use std::time::Instant;

fn main() {
    let mut doc = String::with_capacity(9 << 20);
    let mut i = 0usize;
    while doc.len() < (8 << 20) {
        if i % 20 == 0 {
            let _ = write!(doc, "[section_{i}]\n; comment line {i}\n");
        }
        let _ = write!(
            doc,
            "key_{i} = value number {} ; inline\n  continued {i}\n",
            i * 7
        );
        i += 1;
    }
    let config = inih::Config::default();
    let (mut best, mut events, mut bytes) = (f64::MAX, 0usize, 0usize);
    for _ in 0..20 {
        let t = Instant::now();
        let r = inih::parse_string_length(doc.as_bytes(), &config, |e| {
            events += 1;
            bytes +=
                e.section.len() + e.name.map_or(0, <[u8]>::len) + e.value.map_or(0, <[u8]>::len);
            true
        });
        if r.is_err() {
            std::process::exit(1);
        }
        best = best.min(t.elapsed().as_secs_f64());
    }
    #[allow(clippy::cast_precision_loss)]
    let mb = doc.len() as f64 / 1e6;
    println!(
        "{:.1} MB/s (best of 20, {mb:.2} MB, {} events/run, checksum {})",
        mb / best,
        events / 20,
        bytes / 20
    );
}
