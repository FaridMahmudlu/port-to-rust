"""Build the strangler shim: a copy of FastCSV's lib/src (tests included)
whose StrictCsvParser.consume() runs the Rust scanner and replays its events
to the callback handler. The Java consume() stays, renamed, unused.

usage: python3 make_shim.py <FastCSV repo> <out dir> [--upstream]
"""
import shutil
import sys
from pathlib import Path

repo, out = Path(sys.argv[1]), Path(sys.argv[2])
shutil.rmtree(out, ignore_errors=True)
shutil.copytree(repo / "lib", out, ignore=shutil.ignore_patterns("build"))
if "--upstream" in sys.argv:
    sys.exit(0)

pkg = out / "src/main/java/de/siegmar/fastcsv/reader"
p = pkg / "StrictCsvParser.java"
code = p.read_text()
decl = "    boolean consume(final char[] lBuf, final int lLen) {\n"
assert code.count(decl) == 1, "consume() not found"
code = code.replace(decl, """\
    // --- port-to-rust shim -------------------------------------------------
    private final int[] rsState = new int[10];
    private final int[] rsEvents = new int[4 * 256];

    boolean consume(final char[] lBuf, final int lLen) {
        final int[] st = rsState;
        st[0] = csvBuffer.pos;
        st[1] = csvBuffer.begin;
        st[2] = status;
        st[3] = firstField ? 1 : 0;
        st[4] = lines;
        st[6] = (commentsEnabled ? 1 : 0) | (allowExtraCharsAfterClosingQuote ? 2 : 0);
        st[7] = fsep;
        st[8] = qChar;
        st[9] = cChar;
        final int n = StrictCsvParserRs.consume0(lBuf, lLen, st, rsEvents);
        // fields the Java consume() assigns as it goes
        lines = st[4];
        firstField = st[3] != 0;
        final int[] ev = rsEvents;
        for (int i = 0; i < n;) {
            switch (ev[i]) {
                case 1 -> {
                    callbackHandler.addField(lBuf, ev[i + 1], ev[i + 2], ev[i + 3] != 0);
                    i += 4;
                }
                case 2 -> {
                    callbackHandler.setComment(lBuf, ev[i + 1], ev[i + 2]);
                    i += 3;
                }
                case 3 -> {
                    callbackHandler.setEmpty();
                    i += 1;
                }
                default -> {
                    final char c = (char) ev[i + 1];
                    throw new CsvParseException(Util.escapeControlCharacters(
                        "Unexpected character after closing quote: '%c' (0x%x) (record starting at line %d)"
                            .formatted(c, (int) c, startingLineNumber)));
                }
            }
        }
        status = st[2];
        csvBuffer.pos = st[0];
        csvBuffer.begin = st[1];
        return st[5] != 0;
    }

    boolean javaConsume(final char[] lBuf, final int lLen) {
""")
p.write_text(code)
(pkg / "StrictCsvParserRs.java").write_text("""\
package de.siegmar.fastcsv.reader;

/// port-to-rust shim: the Rust scanner, loaded from -Dfastcsv.rs.lib=<path>.
final class StrictCsvParserRs {

    static {
        System.load(System.getProperty("fastcsv.rs.lib"));
    }

    private StrictCsvParserRs() {
    }

    static native int consume0(char[] buf, int len, int[] state, int[] events);

}
""")
print(f"shim: {out}")
