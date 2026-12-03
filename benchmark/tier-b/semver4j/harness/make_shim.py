"""Build the strangler shim: a copy of semver4j's sources (tests included)
whose Semver constructor asks Rust to parse. The original constructor body
stays and runs when Rust is not asked (null value or type).

usage: python3 make_shim.py <semver4j repo> <out dir> [--upstream]
"""
import shutil
import sys
from pathlib import Path

repo, out = Path(sys.argv[1]), Path(sys.argv[2])
shutil.rmtree(out, ignore_errors=True)
shutil.copytree(repo / "src", out / "src")
if "--upstream" in sys.argv:
    sys.exit(0)

pkg = out / "src/main/java/com/vdurmont/semver4j"
p = pkg / "Semver.java"
code = p.read_text()
decl = "    public Semver(String value, SemverType type) {\n"
assert code.count(decl) == 1, "constructor not found"
code = code.replace(decl, decl + """\
        this(value, type, SemverRs.parse(value, type));
    }

    // --- port-to-rust shim: Rust parses; Java keeps the fields and objects ---
    private Semver(String value, SemverType type, int[] rs) {
        if (rs != null) {
            this.originalValue = value;
            this.type = type;
            String v = value.substring(rs[1], rs[2]);
            this.value = v;
            switch (rs[0]) {
                case 1: throw new SemverException("The build cannot be empty.");
                case 2: throw new SemverException("Invalid version (no major version): " + v);
                case 3: throw new SemverException("Invalid version (no minor version): " + v);
                case 4: throw new SemverException("Invalid version (no patch version): " + v);
                case 5: throw new SemverException("The version is invalid: " + v);
                default: break;
            }
            // Integer.valueOf, like the original: same cache, same identities
            this.major = Integer.valueOf(rs[3]);
            this.minor = rs[4] != 0 ? Integer.valueOf(rs[5]) : null;
            this.patch = rs[6] != 0 ? Integer.valueOf(rs[7]) : null;
            this.build = rs[8] < 0 ? null : value.substring(rs[8], rs[9]);
            String[] suffix = new String[rs[10]];
            for (int i = 0; i < suffix.length; i++) {
                suffix[i] = value.substring(rs[11 + 2 * i], rs[12 + 2 * i]);
            }
            this.suffixTokens = suffix;
            return;
        }
""")
p.write_text(code)
(pkg / "SemverRs.java").write_text("""\
package com.vdurmont.semver4j;

/** port-to-rust shim: the Rust parser, loaded from -Dsemver4j.rs.lib=<path>. */
final class SemverRs {
    static {
        System.load(System.getProperty("semver4j.rs.lib"));
    }

    private SemverRs() {}

    private static native int[] parse0(String value, int type);

    static int[] parse(String value, Semver.SemverType type) {
        if (value == null || type == null) return null;
        return parse0(value, type.ordinal());
    }
}
""")
print(f"shim: {out}")
