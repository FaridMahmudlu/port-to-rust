# Evals

Small fixture projects with known semantic traps, plus `evals.json` describing the
prompt and pass criteria for each scenario. Use them to check that the skill works,
and that changes to the skill improve it, with any agent.

| Fixture | Language | Traps |
|---------|----------|-------|
| `fixtures/python-cli` | Python | floor division, banker's rounding, float `str()`, dict order, `json.dumps` separators, exit codes |
| `fixtures/c-lib` | C | manual memory, `strtok` delimiter merging, `atoi` leniency, header/source units |
| `fixtures/ts-lib` | TypeScript | `parseFloat` leniency, `toFixed` rounding, union types, default `sort()` order |
| `fixtures/go-cli` | Go | `fmt` float/map formatting, `encoding/json` key order and HTML escaping, per-rune case mapping, `int32` wrap, shifts ≥ 64, Unicode `Fields` |
| `fixtures/java-cli` | Java | `HashMap` order, `Double.toString`, `String.format` HALF_UP, `Math.round`, `split` trailing empties, `parseDouble` leniency, `int` wrap |

Each CLI fixture ships `golden/` cases whose `expected_*` files were recorded from the
original with `diff_test.py --record`.

## Running an eval manually
1. Copy a fixture to a scratch directory and install the skill there (`./install.sh --project <dir>`).
2. Start your agent in that directory and give it the eval's `prompt`.
3. Check every item in `expectations`. For CLI fixtures the decisive check is:
   ```bash
   python3 .agents/skills/port-to-rust/scripts/diff_test.py \
     --rust "<path to built Rust binary>" --cases golden
   ```

## Re-recording goldens
Only when the fixture's original code changes:
```bash
cd evals/fixtures/python-cli
python3 ../../../skills/port-to-rust/scripts/diff_test.py --original "python3 -m stats.cli" --cases golden --record
cd ../c-lib && make && python3 ../../../skills/port-to-rust/scripts/diff_test.py --original ./tok --cases golden --record
cd ../go-cli && go build -o wordstat . && python3 ../../../skills/port-to-rust/scripts/diff_test.py --original ./wordstat --cases golden --record
cd ../java-cli && make && python3 ../../../skills/port-to-rust/scripts/diff_test.py --original "env -u JAVA_TOOL_OPTIONS -u _JAVA_OPTIONS java -cp build com.example.ledger.Main" --cases golden --record
```
