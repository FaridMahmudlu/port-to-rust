// Benchmark: original go-version on fixed inputs (same set as rust/examples/bench.rs).
package main

import (
	"fmt"
	"time"

	version "github.com/hashicorp/go-version"
)

var sink int

func bench(name string, f func(i int)) {
	const n = 1_000_000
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
	strs := []string{"1.2.3", "v1.2.3-beta.1+build.5", "1.0.0-rc.1", "10.20.30.40", "2.0.0+meta", "0.0.1-alpha"}
	cons := []string{">= 1.0, < 1.4", "~> 1.2.3", "!= 2.0.0", "> 1.0.0-beta, <= 2.0"}
	vs := make([]*version.Version, len(strs))
	for i, s := range strs {
		vs[i] = version.Must(version.NewVersion(s))
	}
	cs := make([]version.Constraints, len(cons))
	for i, c := range cons {
		cs[i] = version.MustConstraints(version.NewConstraint(c))
	}
	bench("NewVersion", func(i int) { v, _ := version.NewVersion(strs[i%len(strs)]); sink += v.Segments()[0] })
	bench("Compare", func(i int) { sink += vs[i%len(vs)].Compare(vs[(i+1)%len(vs)]) })
	bench("String", func(i int) { sink += len(vs[i%len(vs)].String()) })
	bench("NewConstraint", func(i int) { c, _ := version.NewConstraint(cons[i%len(cons)]); sink += len(c) })
	bench("Check", func(i int) {
		if cs[i%len(cs)].Check(vs[i%len(vs)]) {
			sink++
		}
	})
	if sink == 42 {
		fmt.Println()
	}
}
