// Differential driver for i18n-js's number helpers. Copied into __tests__/ of
// both the upstream copy and the shim copy, so the same vitest/TS pipeline
// runs both; each run writes one JSON line per case to $DIFF_OUT.
// env: DIFF_N (cases), DIFF_SEED, DIFF_OUT
import fs from "node:fs";
import BigNumber from "bignumber.js";
import { formatNumber } from "../src/helpers/formatNumber";
import { numberToDelimited } from "../src/helpers/numberToDelimited";

const N = Number(process.env.DIFF_N ?? 1000);
let seed = Number(process.env.DIFF_SEED ?? 1) >>> 0;
const rnd = () => {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const int = (n: number) => Math.floor(rnd() * n);
const pick = <T,>(a: readonly T[]): T => a[int(a.length)];

const digits = (n: number) => Array.from({ length: n }, () => String(int(10))).join("");
const MODES = ["up", "down", "truncate", "halfUp", "default", "halfDown", "halfEven",
  "banker", "ceiling", "ceil", "floor", "bogus", ""] as const;
const WS = [" ", "\t", "\n", String.fromCharCode(0xa0), String.fromCharCode(0x2028), String.fromCharCode(0xfeff)];

function numericString(): string {
  let s = pick(["", "", "", "-", "+"]);
  const shape = int(6);
  if (shape === 0) s += digits(1 + int(25));
  else if (shape === 1) s += digits(int(6)) + "." + digits(int(20));
  else if (shape === 2) s += digits(1 + int(4)) + pick(["e", "E"]) + pick(["", "-", "+"]) + digits(1 + int(3));
  else if (shape === 3) s += pick(["0.000", "0.5", "1.5", "2.5", "999.995", "0.0005", "-0", "1_000", "5.", ".5"]);
  else if (shape === 4) s += digits(1 + int(4)) + "." + digits(1 + int(4)) + "e" + pick(["", "-"]) + String(int(30));
  else s += pick(["Infinity", "NaN", "abc", "", "0x1F", "0b101", "0o17", "1e", "--1", "1.2.3", "١٢٣", "1,000", "Infinity1"]);
  if (int(6) === 0) s = pick(WS) + s;
  if (int(6) === 0) s = s + pick(WS);
  return s;
}

function numberValue(): number {
  const shape = int(7);
  if (shape === 0) return int(2_000_000) - 1_000_000;
  if (shape === 1) return (rnd() - 0.5) * 10 ** (int(30) - 10);
  if (shape === 2) return Math.round((rnd() - 0.5) * 2e6) / pick([10, 100, 1000, 8, 200]);
  if (shape === 3) return pick([0, -0, NaN, Infinity, -Infinity, 0.5, 1.5, 2.5, -2.5, 1e21, 1e-7, 123e-20,
    Number.MAX_SAFE_INTEGER, Number.MAX_VALUE, Number.MIN_VALUE, 0.1 + 0.2, 1.005, 999.995]);
  if (shape === 4) return (rnd() - 0.5) * 2 ** int(80);
  if (shape === 5) return Number((rnd() * 1000).toFixed(int(6)));
  return -int(1000) / 3;
}

function input(): unknown {
  const k = int(10);
  if (k < 5) return numberValue();
  if (k < 9) return numericString();
  for (;;) {
    try {
      return new BigNumber(numericString());
    } catch {
      // BigNumber.DEBUG is on in this repo: invalid strings throw
    }
  }
}

const piece = () => pick(["", ",", ".", " ", "'", "$", "$$", "$&", "$'", "$`", "%n", "%u", "abc", String.fromCharCode(0xa0)]);
function fmt(): string | undefined | null {
  if (int(3) === 0) return pick([undefined, null]);
  return pick(["%n", "%u%n", "%n %u", "(%n)", "%n%n", "%u", "x", "%n $& %u", "%u $' %n", "-%u%n"]);
}

function formatOptions(): Record<string, unknown> {
  const precision = pick([null, null, 0, 1, 2, 3, 5, 10, 20, -1, -2, -5, 25]);
  return {
    raise: int(4) === 0,
    precision,
    significant: int(3) === 0,
    roundMode: pick(MODES),
    format: fmt(),
    negativeFormat: fmt(),
    delimiter: int(8) === 0 ? undefined : pick(["", ",", ".", " ", "'", "$&", "$$"]),
    separator: pick(["", ".", ",", "$'", undefined, piece()]),
    stripInsignificantZeros: int(2) === 0,
    unit: pick(["", "$", "€", "$&", "$`", "%n", "USD", " kg"]),
  };
}

const show = (v: unknown) =>
  typeof v === "number" ? (Object.is(v, -0) ? "num:-0" : `num:${v}`)
  : BigNumber.isBigNumber(v) ? `big:${(v as BigNumber).toString()}`
  : `str:${JSON.stringify(v)}`;

const run = (f: () => string) => {
  try {
    return { ok: f() };
  } catch (e) {
    return { err: String((e as Error).message) };
  }
};

test("differential cases", () => {
  const lines: string[] = [];
  const pattern = /(\d)(?=(\d\d\d)+(?!\d))/g;
  for (let i = 0; i < N; i++) {
    const v = input();
    if (int(4) === 0) {
      const o = { raise: int(4) === 0, delimiter: pick([",", ".", " ", "", "$&", "$$"]),
        separator: pick([".", ",", "", "$'"]), delimiterPattern: pattern };
      lines.push(JSON.stringify({ i, f: "delim", v: show(v), o: { ...o, delimiterPattern: undefined },
        r: run(() => numberToDelimited(v as never, o as never)) }));
    } else {
      const o = formatOptions();
      lines.push(JSON.stringify({ i, f: "format", v: show(v), o, r: run(() => formatNumber(v as never, o as never)) }));
    }
  }
  const hits = (globalThis as Record<string, number>).__i18nRsHits ?? 0;
  lines.push(JSON.stringify({ rs_hits: hits }));
  fs.writeFileSync(process.env.DIFF_OUT ?? "diff_out.jsonl", lines.join("\n") + "\n");
}, 600_000);
