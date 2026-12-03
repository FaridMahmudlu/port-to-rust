#!/usr/bin/env bash
# Run FastCSV's unit and integration tests, unmodified, against upstream and
# against the shim (StrictCsvParser's scanner in Rust through JNI).
# needs: FASTCSV_SRC=<clone of osiegmar/FastCSV>
# Gradle is not used (its plugins and toolchain are not needed to run the
# tests): main is compiled for Java 17 as upstream does, the tests with JDK
# 21 --enable-preview (they use unnamed variables), dependencies from
# harness/test-deps.pom.xml (versions from gradle/libs.versions.toml).
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${FASTCSV_SRC:?set FASTCSV_SRC to a clone of osiegmar/FastCSV}"
deps="${FASTCSV_DEPS:-$HOME/.cache/port-to-rust/fastcsv-deps}"
if [ ! -f "$deps/assertj-core-3.27.7.jar" ]; then
  mvn -q -B -f "$here/harness/test-deps.pom.xml" dependency:copy-dependencies -DoutputDirectory="$deps"
fi
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
(cd "$here/.." && cargo build -q --release -p fastcsv-jni)
lib="$(cd "${CARGO_TARGET_DIR:-$here/../target}" && pwd)/release/libfastcsv_jni.so"
cp_deps="$(ls "$deps"/*.jar | tr '\n' ':')"
run() { # <tree>
  mkdir -p "$1/out/main" "$1/out/test"
  javac -nowarn --release 17 -encoding UTF-8 -d "$1/out/main" \
    $(find "$1/src/main" -name '*.java' ! -name module-info.java) 2>/dev/null
  javac -nowarn --release 21 --enable-preview -parameters -encoding UTF-8 -d "$1/out/test" -cp "$1/out/main:$cp_deps" \
    $(find "$1/src/common" "$1/src/test" "$1/src/intTest" -name '*.java' ! -name module-info.java) 2>/dev/null
  # the tests open resources relative to lib/
  (cd "$1" && java --enable-preview -Dfastcsv.rs.lib="$lib" \
    -jar "$deps/junit-platform-console-standalone-6.1.3.jar" execute --disable-banner --details=summary \
    -cp "$1/out/main:$1/out/test:$cp_deps:$1/src/intTest/resources" --scan-classpath 2>&1 \
    | grep -aE 'tests (successful|failed)' | tr -s ' []' ' ' | tr '\n' ' ') || true
}
python3 "$here/harness/make_shim.py" "$FASTCSV_SRC" "$work/up" --upstream
python3 "$here/harness/make_shim.py" "$FASTCSV_SRC" "$work/shim" > /dev/null
echo "upstream: $(run "$work/up")"
line="$(run "$work/shim")"
echo "shim:     $line"
pass=$(grep -oE '[0-9]+ tests successful' <<<"$line" | grep -oE '[0-9]+' || echo 0)
fail=$(grep -oE '[0-9]+ tests failed' <<<"$line" | grep -oE '[0-9]+' || echo 0)
echo "pass=${pass} fail=${fail}"
