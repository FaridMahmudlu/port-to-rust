// Build the strangler shim: a copy of the i18n-js repo (sources and tests,
// node_modules linked) whose formatNumber() and numberToDelimited() helpers
// call the Rust addon. The original functions are kept, renamed, and run for
// every call the Rust side does not model.
// usage: node make_shim.mjs <upstream repo> <addon .so> <out dir>
import fs from 'node:fs';
import path from 'node:path';

const [src, addon, out] = process.argv.slice(2);
fs.rmSync(out, {recursive: true, force: true});
fs.cpSync(src, out, {recursive: true, filter: p => !/(^|\/)(node_modules|\.git|coverage)$/.test(p)});
fs.symlinkSync(path.join(src, 'node_modules'), path.join(out, 'node_modules'));
const helpers = path.join(out, 'src', 'helpers');
fs.copyFileSync(addon, path.join(helpers, 'i18n_rs.node'));

const common = `
// --- port-to-rust shim ---
import { createRequire as _createRequire } from "node:module";
import _BigNumber from "bignumber.js";
const _rs = _createRequire(import.meta.url)("./i18n_rs.node");
// ToString of a primitive; null for anything that could run user code or is
// not well-formed UTF-16 (the addon takes UTF-8).
const _str = (v: unknown): string | null =>
  typeof v === "string" ? (v.isWellFormed() ? v : null)
  : v === undefined || v === null || typeof v === "number" || typeof v === "boolean" ? String(v)
  : null;
const _input = (v: unknown): number | string | null =>
  typeof v === "number" ? v
  : typeof v === "string" ? (v.isWellFormed() ? v : null)
  : _BigNumber.isBigNumber(v) ? (v as _BigNumber).toString()
  : null;
const _call = (f: () => string | null): string | null => {
  try {
    const r = f();
    // counted so the harness can show how many calls Rust really served
    if (r !== null) (globalThis as Record<string, number>).__i18nRsHits = ((globalThis as Record<string, number>).__i18nRsHits ?? 0) + 1;
    return r;
  } catch (error) {
    throw new Error((error as Error).message);
  }
};
`;

function patch(file, name, wrapper) {
  const p = path.join(helpers, file);
  const code = fs.readFileSync(p, 'utf8');
  const decl = `export function ${name}(`;
  if (!code.includes(decl)) throw new Error(`${name} not found in ${file}`);
  fs.writeFileSync(p, code.replace(decl, `function _js_${name}(`) + common + wrapper);
}

patch('formatNumber.ts', 'formatNumber', `
export function formatNumber(input: Numeric, options: FormatNumberOptions): string {
  const fallback = () => _js_formatNumber(input, options);
  const value = _input(input);
  if (value === null || typeof options !== "object" || options === null) return fallback();
  const o = options as unknown as Record<string, unknown>;
  const precision = o.precision;
  if (!(precision === null || (typeof precision === "number" && Number.isFinite(precision)))) return fallback();
  const roundMode = _str(o.roundMode);
  const fmt = o.format ?? null;
  const neg = o.negativeFormat ?? null;
  if (roundMode === null || (fmt !== null && _str(fmt) === null) || (neg !== null && _str(neg) === null)) return fallback();
  if ((fmt !== null && typeof fmt !== "string") || (neg !== null && typeof neg !== "string")) return fallback();
  const delimiter = o.delimiter === undefined ? "," : _str(o.delimiter);
  const separator = o.separator ? _str(o.separator) : "";
  const unit = _str(o.unit);
  if (delimiter === null || separator === null || unit === null) return fallback();
  const r = _call(() => _rs.formatNumber(value, Boolean(o.raise), precision, Boolean(o.significant), roundMode,
    fmt, neg, delimiter, separator === "" ? null : separator, Boolean(o.stripInsignificantZeros), unit));
  return r === null ? fallback() : r;
}
`);

patch('numberToDelimited.ts', 'numberToDelimited', `
const _DEFAULT_PATTERN = String.raw\`(\\d)(?=(\\d\\d\\d)+(?!\\d))\`;
export function numberToDelimited(input: Numeric, options: NumberToDelimitedOptions): string {
  const fallback = () => _js_numberToDelimited(input, options);
  const value = _input(input);
  if (value === null || typeof options !== "object" || options === null) return fallback();
  const p = options.delimiterPattern;
  if (!(p instanceof RegExp) || p.source !== _DEFAULT_PATTERN || p.flags !== "g") return fallback();
  const o = options as unknown as Record<string, unknown>;
  const delimiter = _str(o.delimiter);
  const separator = o.separator === undefined ? "," : _str(o.separator);
  if (delimiter === null || separator === null) return fallback();
  const r = _call(() => _rs.numberToDelimited(value, Boolean(o.raise), delimiter, separator));
  return r === null ? fallback() : r;
}
`);
console.log('shim: ' + out);
