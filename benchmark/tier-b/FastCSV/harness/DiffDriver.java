// Differential driver: compiled against upstream FastCSV and against the
// shim; reads random CSV data with random settings, from a String and from a
// Reader that hands out a few chars per read() (so records span buffer
// refills), and prints one ASCII line per case.
// usage: java DiffDriver <N> <SEED> <out file>
import de.siegmar.fastcsv.reader.CommentStrategy;
import de.siegmar.fastcsv.reader.CsvReader;
import de.siegmar.fastcsv.reader.CsvRecord;
import java.io.BufferedWriter;
import java.io.Reader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.SplittableRandom;

public class DiffDriver {
    static String c(int... units) {
        StringBuilder sb = new StringBuilder();
        for (int u : units) sb.append((char) u);
        return sb.toString();
    }

    static final String[] ATOMS = {
        "a", "b", "foo", "12", " ", "x y", ",", ",", ";", "\t", "|", "\"", "\"", "\"\"", "'", "''",
        "\r", "\n", "\r\n", "\n\r", "#", "# c", c(0xe9), c(0xd83d, 0xde00), c(0xd800), c(0), c(0x0b), c(0x0c),
    };

    /** A Reader that returns 1..7 chars per read(), deterministic per case. */
    static final class ChunkReader extends Reader {
        final String s;
        final SplittableRandom r;
        int pos;

        ChunkReader(String s, long seed) {
            this.s = s;
            this.r = new SplittableRandom(seed);
        }

        @Override public int read(char[] buf, int off, int len) {
            if (pos >= s.length()) return -1;
            int n = Math.min(Math.min(len, 1 + r.nextInt(7)), s.length() - pos);
            s.getChars(pos, pos + n, buf, off);
            pos += n;
            return n;
        }

        @Override public void close() {}
    }

    static String escape(String s) {
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < s.length(); i++) {
            char ch = s.charAt(i);
            if (ch >= 0x20 && ch < 0x7f && ch != '\\') sb.append(ch);
            else sb.append(String.format("\\u%04x", (int) ch));
        }
        return sb.toString();
    }

    static String read(CsvReader<CsvRecord> reader) {
        StringBuilder sb = new StringBuilder();
        try (reader) {
            for (CsvRecord rec : reader) {
                sb.append(rec.getStartingLineNumber()).append(rec.isComment() ? "#" : "").append(rec.getFields()).append(" / ");
            }
        } catch (Exception e) {
            sb.append(e.getClass().getSimpleName()).append(':').append(e.getMessage());
        }
        return sb.toString();
    }

    public static void main(String[] args) throws Exception {
        int n = Integer.parseInt(args[0]);
        SplittableRandom r = new SplittableRandom(Long.parseLong(args[1]));
        CommentStrategy[] cs = CommentStrategy.values();
        char[] seps = {',', ';', '\t', '|'};
        char[] quotes = {'"', '\''};
        try (BufferedWriter w = Files.newBufferedWriter(Paths.get(args[2]), StandardCharsets.UTF_8)) {
            for (int i = 0; i < n; i++) {
                StringBuilder data = new StringBuilder();
                for (int k = r.nextInt(24); k > 0; k--) data.append(ATOMS[r.nextInt(ATOMS.length)]);
                String text = data.toString();
                char sep = seps[r.nextInt(seps.length)];
                char quote = quotes[r.nextInt(quotes.length)];
                CommentStrategy strategy = cs[r.nextInt(cs.length)];
                boolean extra = r.nextBoolean();
                boolean unclosed = r.nextBoolean();
                boolean skipEmpty = r.nextBoolean();
                boolean allowMissing = r.nextBoolean();
                boolean allowExtra = r.nextBoolean();
                int maxBuffer = r.nextInt(4) == 0 ? 16 + r.nextInt(48) : 16 * 1024 * 1024;
                long chunkSeed = r.nextLong();
                StringBuilder line = new StringBuilder();
                for (int mode = 0; mode < 2; mode++) {
                    CsvReader.CsvReaderBuilder b = CsvReader.builder()
                        .fieldSeparator(sep).quoteCharacter(quote).commentStrategy(strategy).commentCharacter('#')
                        .allowExtraCharsAfterClosingQuote(extra).allowUnclosedQuote(unclosed)
                        .skipEmptyLines(skipEmpty).allowMissingFields(allowMissing).allowExtraFields(allowExtra)
                        .maxBufferSize(maxBuffer);
                    line.append(mode == 0 ? read(b.ofCsvRecord(text)) : read(b.ofCsvRecord(new ChunkReader(text, chunkSeed))));
                    line.append(" || ");
                }
                w.write(escape(line.toString()));
                w.write('\n');
            }
        }
    }
}
