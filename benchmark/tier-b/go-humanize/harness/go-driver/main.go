// Differential driver: runs each case through the original Go package and
// prints one result line per case (same format as the Rust driver).
package main

import (
	"bufio"
	"encoding/hex"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"

	"github.com/dustin/go-humanize"
)

func f64(s string) float64 {
	u, _ := strconv.ParseUint(s, 16, 64)
	return math.Float64frombits(u)
}

func str(s string) string {
	if s == "-" {
		return ""
	}
	b, _ := hex.DecodeString(s)
	return string(b)
}

func i64(s string) int64   { v, _ := strconv.ParseInt(s, 10, 64); return v }
func u64(s string) uint64  { v, _ := strconv.ParseUint(s, 10, 64); return v }
func fb(f float64) string  { return fmt.Sprintf("%016x", math.Float64bits(f)) }
func q(s string) string    { return hex.EncodeToString([]byte(s)) }
func e(err error) string {
	if err == nil {
		return "ok"
	}
	return q(err.Error())
}

func run(a []string) (out string) {
	defer func() {
		if r := recover(); r != nil {
			out = "panic " + q(fmt.Sprint(r))
		}
	}()
	switch a[0] {
	case "Bytes":
		return q(humanize.Bytes(u64(a[1])))
	case "BytesN":
		return q(humanize.BytesN(u64(a[1]), int(i64(a[2]))))
	case "IBytes":
		return q(humanize.IBytes(u64(a[1])))
	case "IBytesN":
		return q(humanize.IBytesN(u64(a[1]), int(i64(a[2]))))
	case "ParseBytes":
		v, err := humanize.ParseBytes(str(a[1]))
		return fmt.Sprintf("%d %s", v, e(err))
	case "Comma":
		return q(humanize.Comma(i64(a[1])))
	case "Commaf":
		return q(humanize.Commaf(f64(a[1])))
	case "CommafWithDigits":
		return q(humanize.CommafWithDigits(f64(a[1]), int(i64(a[2]))))
	case "ParseComma":
		v, err := humanize.ParseComma(str(a[1]))
		return fmt.Sprintf("%d %s", v, e(err))
	case "ParseCommaf":
		v, err := humanize.ParseCommaf(str(a[1]))
		return fb(v) + " " + e(err)
	case "Ftoa":
		return q(humanize.Ftoa(f64(a[1])))
	case "FtoaWithDigits":
		return q(humanize.FtoaWithDigits(f64(a[1]), int(i64(a[2]))))
	case "ComputeSI":
		v, p := humanize.ComputeSI(f64(a[1]))
		return fb(v) + " " + q(p)
	case "SI":
		return q(humanize.SI(f64(a[1]), str(a[2])))
	case "SIWithDigits":
		return q(humanize.SIWithDigits(f64(a[1]), int(i64(a[2])), str(a[3])))
	case "ParseSI":
		v, u, err := humanize.ParseSI(str(a[1]))
		return fb(v) + " " + q(u) + " " + e(err)
	case "FormatFloat":
		return q(humanize.FormatFloat(str(a[1]), f64(a[2])))
	case "FormatInteger":
		return q(humanize.FormatInteger(str(a[1]), int(i64(a[2]))))
	case "Ordinal":
		return q(humanize.Ordinal(int(i64(a[1]))))
	}
	return "unknown"
}

func main() {
	sc := bufio.NewScanner(os.Stdin)
	sc.Buffer(make([]byte, 1<<20), 1<<24)
	w := bufio.NewWriter(os.Stdout)
	defer w.Flush()
	for sc.Scan() {
		fmt.Fprintln(w, run(strings.Split(sc.Text(), "\t")))
	}
}
