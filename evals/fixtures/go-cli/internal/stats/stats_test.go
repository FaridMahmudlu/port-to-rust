package stats

import (
	"math"
	"testing"
)

func TestChecksumWraps(t *testing.T) {
	if got := Checksum("a quick test"); got != -410272764 { // wrapped past MaxInt32
		t.Fatalf("Checksum = %d", got)
	}
}

func TestCountUpperCase(t *testing.T) {
	c := Count([]string{"straße", "STRASSE", "a", "A"})
	if c["STRAßE"] != 1 || c["STRASSE"] != 1 || c["A"] != 2 {
		t.Fatalf("Count = %v", c)
	}
}

func TestMeanBytes(t *testing.T) {
	if got := MeanBytes([]string{"é", "ab"}); got != 2 {
		t.Fatalf("MeanBytes = %v", got)
	}
	if !math.IsNaN(MeanBytes(nil)) {
		t.Fatal("expected NaN")
	}
}

func TestMask(t *testing.T) {
	if Mask(3) != 8 || Mask(64) != 0 || Mask(100) != 0 {
		t.Fatal("Mask")
	}
}
