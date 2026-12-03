// Differential driver over the original go-version package.
package main

import (
	"bufio"
	"encoding/hex"
	"fmt"
	"os"
	"strings"

	version "github.com/hashicorp/go-version"
)

func str(s string) string {
	if s == "-" {
		return ""
	}
	b, _ := hex.DecodeString(s)
	return string(b)
}
func q(s string) string { return hex.EncodeToString([]byte(s)) }

func desc(v *version.Version) string {
	return fmt.Sprintf("%s %s %s %s %v", q(v.String()), q(v.Original()), q(v.Prerelease()), q(v.Metadata()), v.Segments64())
}

func run(a []string) (out string) {
	defer func() {
		if r := recover(); r != nil {
			out = "panic " + q(fmt.Sprint(r))
		}
	}()
	switch a[0] {
	case "NewVersion":
		var v *version.Version
		var err error
		if p := str(a[2]); p != "" {
			v, err = version.NewVersion(str(a[1]), version.WithPrefix(p))
		} else {
			v, err = version.NewVersion(str(a[1]))
		}
		if err != nil {
			return "err " + q(err.Error())
		}
		return desc(v) + " core=" + q(v.Core().String())
	case "NewSemver":
		v, err := version.NewSemver(str(a[1]))
		if err != nil {
			return "err " + q(err.Error())
		}
		return desc(v)
	case "Compare":
		x, err1 := version.NewVersion(str(a[1]))
		y, err2 := version.NewVersion(str(a[2]))
		if err1 != nil || err2 != nil {
			return "skip"
		}
		return fmt.Sprint(x.Compare(y), y.Compare(x), x.Equal(y), x.LessThan(y))
	case "Check":
		c, err := version.NewConstraint(str(a[1]))
		if err != nil {
			return "err " + q(err.Error())
		}
		v, err := version.NewVersion(str(a[2]))
		if err != nil {
			return "cons " + q(c.String())
		}
		res := make([]string, len(c))
		for i, one := range c {
			res[i] = fmt.Sprint(one.Check(v))
		}
		return fmt.Sprint(c.Check(v), " ", strings.Join(res, ","), " ", q(c.String()))
	case "Equals":
		c1, err1 := version.NewConstraint(str(a[1]))
		c2, err2 := version.NewConstraint(str(a[2]))
		if err1 != nil || err2 != nil {
			return "skip"
		}
		return fmt.Sprint(c1.Equals(c2), c1.Equals(c1), c2.Equals(c1))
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
