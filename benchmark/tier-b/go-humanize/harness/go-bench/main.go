// Benchmark: the original Go functions on fixed inputs (same set as
// rust/examples/bench.rs). Prints "name ns/op".
package main

import (
	"fmt"
	"time"

	"github.com/dustin/go-humanize"
)

var sink int

func bench(name string, f func(i int)) {
	const n = 2_000_000
	best := time.Duration(1 << 62)
	for r := 0; r < 5; r++ {
		t := time.Now()
		for i := 0; i < n; i++ {
			f(i)
		}
		if d := time.Since(t); d < best {
			best = d
		}
	}
	fmt.Printf("%s %.1f\n", name, float64(best.Nanoseconds())/n)
}

func main() {
	sizes := []uint64{0, 9, 999, 1000, 82854982, 1 << 40, 18446744073709551615, 123456789}
	strs := []string{"42 MB", "1.5 GiB", "82,854,982", "10 kib", "7 EB", "0.5 tb"}
	floats := []float64{834142.32, 0.000123, 1e21, -2.5, 123456.789, 3.0}
	sis := []string{"2.2345 pF", "1 MB", "47 kΩ", "3.3µF"}
	bench("Bytes", func(i int) { sink += len(humanize.Bytes(sizes[i%len(sizes)])) })
	bench("IBytes", func(i int) { sink += len(humanize.IBytes(sizes[i%len(sizes)])) })
	bench("ParseBytes", func(i int) { v, _ := humanize.ParseBytes(strs[i%len(strs)]); sink += int(v & 1) })
	bench("Comma", func(i int) { sink += len(humanize.Comma(int64(i) * 7919)) })
	bench("Commaf", func(i int) { sink += len(humanize.Commaf(floats[i%len(floats)])) })
	bench("Ftoa", func(i int) { sink += len(humanize.Ftoa(floats[i%len(floats)])) })
	bench("SI", func(i int) { sink += len(humanize.SI(floats[i%len(floats)], "B")) })
	bench("ParseSI", func(i int) { v, _, _ := humanize.ParseSI(sis[i%len(sis)]); sink += int(v) })
	bench("FormatFloat", func(i int) { sink += len(humanize.FormatFloat("#,###.##", floats[i%len(floats)])) })
	bench("Ordinal", func(i int) { sink += len(humanize.Ordinal(i)) })
	if sink == 42 {
		fmt.Println()
	}
}
