// Speed probe, copied into __tests__/ of the upstream copy and of the shim so
// both run through the same vitest/TS pipeline. Writes "case\tns" lines to
// $BENCH_OUT (best of 7 rounds, after warm-up).
import fs from "node:fs";
import { formatNumber } from "../src/helpers/formatNumber";
import { numberToDelimited } from "../src/helpers/numberToDelimited";

const base = { raise: false, precision: 2, significant: false, roundMode: "default", format: "%u%n",
  negativeFormat: "-%u%n", delimiter: ",", separator: ".", stripInsignificantZeros: false, unit: "$" };
const CASES: [string, () => string][] = [
  ["currency 1234567.891", () => formatNumber(1234567.891, base as never)],
  ["currency -0.5 (negative format)", () => formatNumber(-0.5, base as never)],
  ["significant 5 of a long string", () => formatNumber("123456789.123456789",
    { ...base, precision: 5, significant: true, format: "%n" } as never)],
  ["precision -2 (rounder path)", () => formatNumber(987654321, { ...base, precision: -2 } as never)],
  ["numberToDelimited 1234567.891", () => numberToDelimited(1234567.891,
    { delimiter: ",", separator: ".", delimiterPattern: /(\d)(?=(\d\d\d)+(?!\d))/g } as never)],
];

test("bench", () => {
  const out: string[] = [];
  for (const [name, f] of CASES) {
    for (let i = 0; i < 50_000; i++) f();
    let best = Infinity;
    for (let r = 0; r < 7; r++) {
      const n = 100_000;
      const t = process.hrtime.bigint();
      for (let i = 0; i < n; i++) f();
      best = Math.min(best, Number(process.hrtime.bigint() - t) / n);
    }
    out.push(`${name}\t${best.toFixed(0)}`);
  }
  fs.writeFileSync(process.env.BENCH_OUT ?? "bench.tsv", out.join("\n") + "\n");
}, 600_000);
