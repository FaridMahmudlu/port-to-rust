// Differential driver: compiled against the upstream copy and against the
// shim; prints one line per case (parse result or exception, and results of
// the API that builds new Semvers: comparisons, diff, toStrict, withInc...).
// usage: java DiffDriver <N> <SEED> <out file>
import com.vdurmont.semver4j.Semver;
import com.vdurmont.semver4j.Semver.SemverType;
import java.io.BufferedWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.Arrays;
import java.util.SplittableRandom;

public class DiffDriver {
    static String c(int... units) {
        StringBuilder sb = new StringBuilder();
        for (int u : units) sb.append((char) u);
        return sb.toString();
    }

    // non-ASCII atoms by code unit: Nd digits of other scripts (Arabic-Indic,
    // fullwidth, Thai), digits that are not Nd (superscript two, Roman four),
    // a supplementary Nd digit (a surrogate pair), a lone surrogate, NUL, NBSP
    static final String[] ATOMS = {
        "0", "1", "2", "3", "10", "42", "007", "127", "128", "1000", "2147483647", "2147483648", "-1",
        ".", ".", ".", ".", "-", "-", "+", "+", "x", "X", "*", "v", "V", " ", "\t", c(0), c(0xa0),
        "alpha", "beta", "rc", "SNAPSHOT", "a1", "build", "sha.5114f85",
        c(0x661), c(0x669), c(0xff13), c(0xe52), c(0xb2), c(0x2163), c(0xd835, 0xdfce), c(0xd800),
    };

    static String gen(SplittableRandom r) {
        StringBuilder sb = new StringBuilder();
        if (r.nextInt(3) == 0) {
            // mostly well-formed: M.m.p[-pre][+build]
            sb.append(ATOMS[r.nextInt(14)]).append('.').append(ATOMS[r.nextInt(14)]).append('.').append(ATOMS[r.nextInt(14)]);
            if (r.nextBoolean()) sb.append('-').append(ATOMS[30 + r.nextInt(7)]).append('.').append(ATOMS[r.nextInt(8)]);
            if (r.nextBoolean()) sb.append('+').append(ATOMS[30 + r.nextInt(7)]);
        }
        for (int i = r.nextInt(8); i > 0; i--) sb.append(ATOMS[r.nextInt(ATOMS.length)]);
        if (r.nextInt(8) == 0) sb.insert(0, ATOMS[22 + r.nextInt(5)]);
        return sb.toString();
    }

    /** One ASCII line whatever the case holds (lone surrogates included). */
    static String escape(String s) {
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < s.length(); i++) {
            char ch = s.charAt(i);
            if (ch >= 0x20 && ch < 0x7f && ch != '\\') sb.append(ch);
            else sb.append(String.format("\\u%04x", (int) ch));
        }
        return sb.toString();
    }

    static String describe(Semver s) {
        return s.getValue() + "|" + s.getMajor() + "|" + s.getMinor() + "|" + s.getPatch() + "|"
            + Arrays.toString(s.getSuffixTokens()) + "|" + s.getBuild() + "|" + s.getType();
    }

    static String attempt(java.util.concurrent.Callable<Object> f) {
        try {
            Object o = f.call();
            return o instanceof Semver ? describe((Semver) o) : String.valueOf(o);
        } catch (Exception e) {
            return e.getClass().getSimpleName() + ":" + e.getMessage();
        }
    }

    static Semver tryParse(String v, SemverType t) {
        try {
            return new Semver(v, t);
        } catch (RuntimeException e) {
            return null;
        }
    }

    public static void main(String[] args) throws Exception {
        int n = Integer.parseInt(args[0]);
        SplittableRandom r = new SplittableRandom(Long.parseLong(args[1]));
        SemverType[] types = SemverType.values();
        try (BufferedWriter w = Files.newBufferedWriter(Paths.get(args[2]), StandardCharsets.UTF_8)) {
            for (int i = 0; i < n; i++) {
                final String v = gen(r);
                final SemverType t = r.nextInt(50) == 0 ? null : types[r.nextInt(types.length)];
                StringBuilder line = new StringBuilder();
                line.append(attempt(() -> new Semver(v, t)));
                final Semver a = tryParse(v, t);
                final Semver b = tryParse(gen(r), t);
                if (a != null && b != null) {
                    line.append(" || ").append(attempt(() -> a.isGreaterThan(b))).append(',')
                        .append(attempt(() -> a.compareTo(b))).append(',')
                        .append(attempt(() -> a.isEquivalentTo(b))).append(',')
                        .append(attempt(() -> a.isEqualTo(b))).append(',')
                        .append(attempt(() -> a.diff(b)));
                }
                if (a != null) {
                    line.append(" || ").append(attempt(a::toStrict)).append(" ; ")
                        .append(attempt(() -> a.withIncMinor(3))).append(" ; ")
                        .append(attempt(a::nextPatch)).append(" ; ")
                        .append(attempt(() -> a.withSuffix("rc.1"))).append(" ; ")
                        .append(attempt(a::isStable));
                }
                // escape so every case is one line whatever it holds
                w.write(escape(line.toString()));
                w.write('\n');
            }
        }
    }
}
