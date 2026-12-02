// Package stats holds the pure logic of wordstat.
package stats

import "strings"

// Checksum is a 31-multiplier rolling hash over the bytes of s.
// int32 arithmetic wraps on overflow (defined behavior in Go).
func Checksum(s string) int32 {
	var h int32
	for i := 0; i < len(s); i++ {
		h = h*31 + int32(s[i])
	}
	return h
}

// Count upper-cases every word (Go's per-rune mapping: "ß" stays "ß")
// and counts occurrences.
func Count(words []string) map[string]int {
	counts := make(map[string]int)
	for _, w := range words {
		counts[strings.ToUpper(w)]++
	}
	return counts
}

// MeanBytes is the mean length in bytes (not characters). NaN for no words.
func MeanBytes(words []string) float64 {
	total := 0
	for _, w := range words {
		total += len(w)
	}
	return float64(total) / float64(len(words))
}

// Mask returns 1 << n; Go yields 0 when n >= 64.
func Mask(n uint) uint64 {
	return uint64(1) << n
}
