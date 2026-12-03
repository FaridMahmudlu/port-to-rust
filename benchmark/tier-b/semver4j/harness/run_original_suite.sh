#!/usr/bin/env bash
# Run semver4j's JUnit suite, unmodified, against upstream and against the
# shim (Semver's parser in Rust through JNI).
# needs: SEMVER4J_SRC=<clone of vdurmont/semver4j>
# The pom targets Java 1.7, which current JDKs cannot compile, so the sources
# are compiled with javac --release 8 against the pom's own test dependencies.
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${SEMVER4J_SRC:?set SEMVER4J_SRC to a clone of vdurmont/semver4j}"
deps="${SEMVER4J_DEPS:-$HOME/.cache/port-to-rust/semver4j-deps}"
if [ ! -f "$deps/junit-4.12.jar" ]; then
  (cd "$SEMVER4J_SRC" && mvn -q -B dependency:copy-dependencies -DoutputDirectory="$deps")
fi
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
(cd "$here/.." && cargo build -q --release -p semver4j-jni)
lib="$(cd "${CARGO_TARGET_DIR:-$here/../target}" && pwd)/release/libsemver4j_jni.so"
cp_deps="$(ls "$deps"/*.jar | tr '\n' ':')"
run() { # <tree>
  mkdir -p "$1/classes"
  javac -nowarn -Xlint:-options --release 8 -encoding UTF-8 -d "$1/classes" -cp "$cp_deps" \
    $(find "$1/src" -name '*.java') 2>/dev/null
  classes=$(cd "$1/src/test/java" && find . -name '*Test.java' | sed 's|^\./||; s|\.java$||; s|/|.|g' | sort)
  # mockito-all 1.10 (cglib) needs java.lang opened on JDK 17+
  java --add-opens java.base/java.lang=ALL-UNNAMED -Dsemver4j.rs.lib="$lib" -cp "$1/classes:$cp_deps" org.junit.runner.JUnitCore $classes 2>&1 \
    | grep -E '^OK \(|^Tests run:' | sed 's/,  */, /g' || true
}
python3 "$here/harness/make_shim.py" "$SEMVER4J_SRC" "$work/up" --upstream
python3 "$here/harness/make_shim.py" "$SEMVER4J_SRC" "$work/shim" > /dev/null
echo "upstream: $(run "$work/up")"
line="$(run "$work/shim")"
echo "shim:     $line"
# JUnit prints "OK (N tests)" or "Tests run: N, Failures: F"
total=$(grep -oE 'OK \([0-9]+|Tests run: [0-9]+' <<<"$line" | grep -oE '[0-9]+' || echo 0)
fail=$(grep -oE 'Failures: [0-9]+' <<<"$line" | grep -oE '[0-9]+' || echo 0)
echo "pass=$((total - fail)) fail=${fail}"
