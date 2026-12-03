package version

// Strangler shim: parsing, Compare and the constraint checks call the Rust
// port through cgo. The Version and Constraint types stay Go structs, because
// the original tests compare them with reflect.DeepEqual and read private fields.

/*
#cgo LDFLAGS: ${SRCDIR}/libgoversion_ffi.a -lm -ldl -lpthread
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>

typedef struct { uint8_t *ptr; size_t len; size_t cap; } GvBuf;
typedef struct {
	const int64_t *segments; size_t nseg; int64_t si;
	const uint8_t *pre; size_t npre; const uint8_t *meta; size_t nmeta;
} GvVersion;
typedef struct { GvBuf segments; int64_t si; GvBuf pre; GvBuf meta; } GvParsed;

void gv_free(GvBuf b);
bool gv_parse(const uint8_t *p, size_t n, int32_t mode, GvParsed *out, GvBuf *err);
int32_t gv_compare(GvVersion a, GvVersion b);
bool gv_parse_constraint(const uint8_t *p, size_t n, int32_t *op, GvBuf *ver, GvBuf *err);
bool gv_check(int32_t op, GvVersion v, GvVersion c);
*/
import "C"

import (
	"encoding/binary"
	"errors"
	"regexp"
	"unsafe"
)

func take(b C.GvBuf) []byte {
	if b.ptr == nil {
		return nil
	}
	out := C.GoBytes(unsafe.Pointer(b.ptr), C.int(b.len))
	C.gv_free(b)
	return out
}

func sptr(s string) (*C.uint8_t, C.size_t) {
	if len(s) == 0 {
		return nil, 0
	}
	// The module targets go1.16, so no unsafe.StringData: read the string header's data pointer.
	return (*C.uint8_t)(*(*unsafe.Pointer)(unsafe.Pointer(&s))), C.size_t(len(s))
}

func view(v *Version) C.GvVersion {
	var cv C.GvVersion
	if len(v.segments) > 0 {
		cv.segments = (*C.int64_t)(unsafe.Pointer(&v.segments[0]))
		cv.nseg = C.size_t(len(v.segments))
	}
	cv.si = C.int64_t(v.si)
	cv.pre, cv.npre = sptr(v.pre)
	cv.meta, cv.nmeta = sptr(v.metadata)
	return cv
}

func newVersion(v string, pattern *regexp.Regexp) (*Version, error) {
	mode := C.int32_t(0)
	if pattern == semverRegexp && semverRegexp != nil {
		mode = 1
	}
	var out C.GvParsed
	var e C.GvBuf
	p, n := sptr(v)
	if !C.gv_parse(p, n, mode, &out, &e) {
		return nil, errors.New(string(take(e)))
	}
	raw := take(out.segments)
	segs := make([]int64, len(raw)/8)
	for i := range segs {
		segs[i] = int64(binary.LittleEndian.Uint64(raw[8*i:]))
	}
	return &Version{
		metadata: string(take(out.meta)),
		pre:      string(take(out.pre)),
		segments: segs,
		si:       int(out.si),
		original: v,
	}, nil
}

func (v *Version) Compare(other *Version) int {
	return int(C.gv_compare(view(v), view(other)))
}

func parseSingle(v string) (*Constraint, error) {
	var op C.int32_t
	var ver, e C.GvBuf
	p, n := sptr(v)
	if !C.gv_parse_constraint(p, n, &op, &ver, &e) {
		return nil, errors.New(string(take(e)))
	}
	check, err := NewVersion(string(take(ver)))
	if err != nil {
		return nil, err
	}
	o := operator(op)
	return &Constraint{f: checkFor(o), op: o, check: check, original: v}, nil
}

// checkFor returns the constraint function for an operator; each one calls Rust.
// Constraint.f stays a func value, as in the original struct.
func checkFor(o operator) constraintFunc {
	switch o {
	case notEqual:
		return constraintNotEqual
	case greaterThan:
		return constraintGreaterThan
	case lessThan:
		return constraintLessThan
	case greaterThanEqual:
		return constraintGreaterThanEqual
	case lessThanEqual:
		return constraintLessThanEqual
	case pessimistic:
		return constraintPessimistic
	}
	return constraintEqual
}

func rustCheck(o operator, v, c *Version) bool { return bool(C.gv_check(C.int32_t(o), view(v), view(c))) }

func constraintEqual(v, c *Version) bool            { return rustCheck(equal, v, c) }
func constraintNotEqual(v, c *Version) bool         { return rustCheck(notEqual, v, c) }
func constraintGreaterThan(v, c *Version) bool      { return rustCheck(greaterThan, v, c) }
func constraintLessThan(v, c *Version) bool         { return rustCheck(lessThan, v, c) }
func constraintGreaterThanEqual(v, c *Version) bool { return rustCheck(greaterThanEqual, v, c) }
func constraintLessThanEqual(v, c *Version) bool    { return rustCheck(lessThanEqual, v, c) }
func constraintPessimistic(v, c *Version) bool      { return rustCheck(pessimistic, v, c) }
