package humanize

// Strangler shim: the exported functions below replace the Go originals and
// call the Rust port through cgo. Everything else in the package (big.*,
// times.go, english/) is the untouched Go code.

/*
#cgo LDFLAGS: ${SRCDIR}/libhumanize_ffi.a -lm -ldl -lpthread
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>

typedef struct { uint8_t *ptr; size_t len; size_t cap; } HzBuf;

void hz_free(HzBuf b);
HzBuf hz_bytes(uint64_t s);
HzBuf hz_bytes_n(uint64_t s, int64_t n);
HzBuf hz_ibytes(uint64_t s);
HzBuf hz_ibytes_n(uint64_t s, int64_t n);
bool hz_parse_bytes(const uint8_t *p, size_t n, uint64_t *out, HzBuf *err);
HzBuf hz_comma(int64_t v);
HzBuf hz_commaf(double v);
HzBuf hz_commaf_with_digits(double v, int64_t d);
bool hz_parse_comma(const uint8_t *p, size_t n, int64_t *out, HzBuf *err);
bool hz_parse_commaf(const uint8_t *p, size_t n, double *out, HzBuf *err);
HzBuf hz_ftoa(double v);
HzBuf hz_ftoa_with_digits(double v, int64_t d);
HzBuf hz_compute_si(double v, double *out);
HzBuf hz_si(double v, const uint8_t *p, size_t n);
HzBuf hz_si_with_digits(double v, int64_t d, const uint8_t *p, size_t n);
bool hz_parse_si(const uint8_t *p, size_t n, double *out, HzBuf *unit, HzBuf *err);
bool hz_format_float(const uint8_t *p, size_t n, double v, HzBuf *out, HzBuf *err);
HzBuf hz_ordinal(int64_t x);
*/
import "C"

import (
	"bytes"
	"errors"
	"fmt"
	"strconv"
	"unsafe"
)

func take(b C.HzBuf) string {
	if b.ptr == nil {
		return ""
	}
	s := C.GoStringN((*C.char)(unsafe.Pointer(b.ptr)), C.int(b.len))
	C.hz_free(b)
	return s
}

func ptr(s string) (*C.uint8_t, C.size_t) {
	if len(s) == 0 {
		return nil, 0
	}
	return (*C.uint8_t)(unsafe.Pointer(unsafe.StringData(s))), C.size_t(len(s))
}

// decodeErr rebuilds the error value the Go original returns (same type, same text).
func decodeErr(b C.HzBuf) error {
	e := take(b)
	kind, rest := e[0], e[1:]
	switch kind {
	case 'S', 'R':
		i := bytes.IndexByte([]byte(rest), 0)
		ne := &strconv.NumError{Func: rest[:i], Num: rest[i+1:], Err: strconv.ErrSyntax}
		if kind == 'R' {
			ne.Err = strconv.ErrRange
		}
		return ne
	case 'L':
		return fmt.Errorf("too large: %v", rest)
	case 'U':
		return fmt.Errorf("unhandled size name: %v", rest)
	case 'I':
		return errInvalid
	}
	return errors.New("bridge: unknown error kind")
}

func Bytes(s uint64) string          { return take(C.hz_bytes(C.uint64_t(s))) }
func BytesN(s uint64, n int) string  { return take(C.hz_bytes_n(C.uint64_t(s), C.int64_t(n))) }
func IBytes(s uint64) string         { return take(C.hz_ibytes(C.uint64_t(s))) }
func IBytesN(s uint64, n int) string { return take(C.hz_ibytes_n(C.uint64_t(s), C.int64_t(n))) }

func ParseBytes(s string) (uint64, error) {
	var out C.uint64_t
	var e C.HzBuf
	p, n := ptr(s)
	if !C.hz_parse_bytes(p, n, &out, &e) {
		return 0, decodeErr(e)
	}
	return uint64(out), nil
}

func Comma(v int64) string   { return take(C.hz_comma(C.int64_t(v))) }
func Commaf(v float64) string { return take(C.hz_commaf(C.double(v))) }
func CommafWithDigits(f float64, decimals int) string {
	return take(C.hz_commaf_with_digits(C.double(f), C.int64_t(decimals)))
}

func ParseComma(s string) (int64, error) {
	var out C.int64_t
	var e C.HzBuf
	p, n := ptr(s)
	if !C.hz_parse_comma(p, n, &out, &e) {
		return int64(out), decodeErr(e)
	}
	return int64(out), nil
}

func ParseCommaf(s string) (float64, error) {
	var out C.double
	var e C.HzBuf
	p, n := ptr(s)
	if !C.hz_parse_commaf(p, n, &out, &e) {
		return float64(out), decodeErr(e)
	}
	return float64(out), nil
}

func Ftoa(num float64) string { return take(C.hz_ftoa(C.double(num))) }
func FtoaWithDigits(num float64, digits int) string {
	return take(C.hz_ftoa_with_digits(C.double(num), C.int64_t(digits)))
}

func ComputeSI(input float64) (float64, string) {
	var out C.double
	prefix := take(C.hz_compute_si(C.double(input), &out))
	return float64(out), prefix
}

func SI(input float64, unit string) string {
	p, n := ptr(unit)
	return take(C.hz_si(C.double(input), p, n))
}

func SIWithDigits(input float64, decimals int, unit string) string {
	p, n := ptr(unit)
	return take(C.hz_si_with_digits(C.double(input), C.int64_t(decimals), p, n))
}

func ParseSI(input string) (float64, string, error) {
	var out C.double
	var u, e C.HzBuf
	p, n := ptr(input)
	ok := C.hz_parse_si(p, n, &out, &u, &e)
	unit := take(u)
	if !ok {
		err := decodeErr(e)
		if err == errInvalid {
			return 0, "", err
		}
		return float64(out), unit, err
	}
	return float64(out), unit, nil
}

func FormatFloat(format string, n float64) string {
	var out, e C.HzBuf
	p, l := ptr(format)
	if !C.hz_format_float(p, l, C.double(n), &out, &e) {
		panic(take(e)) // same message as the Go panic (a string, where Go's index panic is a runtime.Error)
	}
	return take(out)
}

func FormatInteger(format string, n int) string { return FormatFloat(format, float64(n)) }

func Ordinal(x int) string { return take(C.hz_ordinal(C.int64_t(x))) }
