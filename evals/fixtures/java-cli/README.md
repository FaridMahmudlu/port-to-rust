# Fixture: java-cli

Small Java CLI (`ledger`) used to evaluate the skill. Traps:
- `HashMap` iteration order (by hash bucket, not insertion), including after a resize.
- Float summation in that order (`sum: 9999998.93`).
- `Double.toString` (`1.0E7`, `1.0E-4`, `-0.0`, `NaN`, `Infinity`).
- `String.format("%.2f")` is HALF_UP on the decimal digits (`1.005` → `1.01`).
- `Math.round` (`-2.5` → `-2`, `NaN` → `0`, `Infinity` → `Long.MAX_VALUE`).
- `String.split(",")` drops trailing empty fields; `trim()`; `Double.parseDouble`
  accepts `" 3 "`, `"1d"`, `"+7"` and rejects `"0x10"` and `"1_000"`.
- `int` overflow wraps (checksum, `scale * 1_000_000_000`).
- `BufferedReader.readLine` strips `\r\n`; exception messages and exit codes.

Build: `make` (needs JDK 17+). Tests: `make test`.
Run: `printf 'a,1.005\n' | java -cp build com.example.ledger.Main 3`

Goldens were recorded with JDK 21 and with `JAVA_TOOL_OPTIONS`/`_JAVA_OPTIONS`
unset (the JVM prints "Picked up ..." to stderr otherwise).
