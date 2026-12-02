// Command wordstat reads words from stdin and prints statistics.
//
// Usage: wordstat <shift>
package main

import (
	"encoding/json"
	"fmt"
	"io"
	"os"
	"strconv"
	"strings"

	"example.com/wordstat/internal/stats"
)

func main() {
	if len(os.Args) != 2 {
		fmt.Fprintln(os.Stderr, "usage: wordstat <shift>")
		os.Exit(2)
	}
	n, err := strconv.Atoi(os.Args[1])
	if err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(2)
	}
	if n < 0 {
		fmt.Fprintln(os.Stderr, "error: negative shift", n)
		os.Exit(2)
	}
	input, err := io.ReadAll(os.Stdin)
	if err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(1)
	}
	words := strings.Fields(string(input))
	counts := stats.Count(words)
	mean := stats.MeanBytes(words)

	fmt.Println("words:", len(words))
	fmt.Println("counts:", counts)
	fmt.Println("mean bytes:", mean, "scaled:", mean*1e6)
	fmt.Println("checksum:", stats.Checksum(strings.Join(words, " ")))
	fmt.Println("mask:", stats.Mask(uint(n)))
	out, err := json.Marshal(counts)
	if err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(1)
	}
	fmt.Println(string(out))
}
