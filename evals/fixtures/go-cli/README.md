# Fixture: go-cli

Small Go CLI (`wordstat`) with two packages, used to evaluate the skill. Traps:
- `fmt.Println` of floats (`2.75e+06`, `NaN`) and of maps (keys sorted).
- `encoding/json`: sorted map keys and HTML escaping (`<B>`, `&`).
- `strings.ToUpper` maps per rune (`ß` stays `ß`; Rust gives `SS`).
- `int32` overflow wraps (the checksum).
- `1 << n` is `0` for `n >= 64`.
- `strings.Fields` splits on Unicode whitespace (NBSP, EM SPACE).
- `len` counts bytes; `strconv.Atoi` error text; exit codes.

Run: `go build -o wordstat . && printf 'a quick test a' | ./wordstat 3`
Tests: `go test ./...`
