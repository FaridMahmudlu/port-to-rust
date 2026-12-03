// Speed probe: ns per `new Semver(...)`, best of 9 rounds after warm-up.
// Prints "case<TAB>ns" lines. usage: java BenchRun
import com.vdurmont.semver4j.Semver;
import com.vdurmont.semver4j.Semver.SemverType;

public class BenchRun {
    static volatile Object sink;

    static void bench(String name, String[] values, SemverType type) {
        int n = 200_000;
        for (int i = 0; i < n * 3; i++) sink = new Semver(values[i % values.length], type);
        long best = Long.MAX_VALUE;
        for (int r = 0; r < 9; r++) {
            long t = System.nanoTime();
            for (int i = 0; i < n; i++) sink = new Semver(values[i % values.length], type);
            best = Math.min(best, System.nanoTime() - t);
        }
        System.out.printf("%s\t%d%n", name, best / n);
    }

    public static void main(String[] args) {
        bench("strict 1.2.3", new String[] {"1.2.3", "10.20.30", "0.0.1"}, SemverType.STRICT);
        bench("strict pre-release + build", new String[] {"1.2.3-beta.4+sha.5114f85", "2.0.0-rc.1+build.123"}, SemverType.STRICT);
        bench("npm v1.x / 1.2.*", new String[] {"v1.x", "1.2.*", " V2.3.4 "}, SemverType.NPM);
        bench("loose 1.2", new String[] {"1.2", "3", "4.5-SNAPSHOT"}, SemverType.LOOSE);
    }
}
