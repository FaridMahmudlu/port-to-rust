// Speed probe: ns per record reading generated CSV, best of 9 rounds after
// warm-up. Prints "case<TAB>ns" lines. usage: java BenchRun
import de.siegmar.fastcsv.reader.CsvReader;
import de.siegmar.fastcsv.reader.CsvRecord;
import java.io.StringReader;
import java.util.function.Supplier;

public class BenchRun {
    static volatile long sink;

    static String data(int records, boolean quoted, int fields) {
        StringBuilder sb = new StringBuilder();
        for (int r = 0; r < records; r++) {
            for (int f = 0; f < fields; f++) {
                if (f > 0) sb.append(',');
                if (quoted && f % 3 == 0) sb.append("\"value ").append(r).append(", \"\"quoted\"\" ").append(f).append('"');
                else sb.append("field").append(r * 31 + f);
            }
            sb.append("\r\n");
        }
        return sb.toString();
    }

    static void bench(String name, int records, Supplier<CsvReader<CsvRecord>> reader) {
        for (int w = 0; w < 30; w++) run(reader);
        long best = Long.MAX_VALUE;
        for (int r = 0; r < 9; r++) {
            long t = System.nanoTime();
            run(reader);
            best = Math.min(best, System.nanoTime() - t);
        }
        System.out.printf("%s\t%d%n", name, best / records);
    }

    static void run(Supplier<CsvReader<CsvRecord>> reader) {
        long n = 0;
        try (CsvReader<CsvRecord> r = reader.get()) {
            for (CsvRecord rec : r) n += rec.getFieldCount();
        } catch (java.io.IOException e) {
            throw new java.io.UncheckedIOException(e);
        }
        sink = n;
    }

    public static void main(String[] args) {
        String plain = data(20_000, false, 10);
        String quoted = data(20_000, true, 10);
        String narrow = data(50_000, false, 2);
        bench("10 plain fields, String", 20_000, () -> CsvReader.builder().ofCsvRecord(plain));
        bench("10 fields, 4 quoted+escaped, String", 20_000, () -> CsvReader.builder().ofCsvRecord(quoted));
        bench("10 plain fields, Reader", 20_000, () -> CsvReader.builder().ofCsvRecord(new StringReader(plain)));
        bench("2 short fields, String", 50_000, () -> CsvReader.builder().ofCsvRecord(narrow));
    }
}
