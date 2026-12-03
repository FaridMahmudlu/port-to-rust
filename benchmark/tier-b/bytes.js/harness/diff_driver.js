// Print bytes(), format() and parse() results for seeded random inputs.
// Run against upstream and against the shim; outputs must be identical.
// usage: node diff_driver.js <module dir> N SEED
'use strict';
const bytes = require(require('path').resolve(process.argv[2]));
const n = +process.argv[3];
let seed = +process.argv[4] >>> 0;
function rnd() { // mulberry32
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}
const pick = (a) => a[Math.floor(rnd() * a.length)];

function value() {
  switch (Math.floor(rnd() * 9)) {
    case 0: return pick([0, -0, NaN, Infinity, -Infinity, 1, 1023, 1024, 1025, 1048575.9, 1e21, 1.2e30, -1.2e30, 5e-324, Number.MAX_VALUE, 2 ** 53]);
    case 1: return Math.floor(rnd() * 4096) * (rnd() < 0.2 ? -1 : 1);
    case 2: return rnd() * 10 ** (rnd() * 25 - 3) * (rnd() < 0.2 ? -1 : 1);
    case 3: return pick([1, 1024, 1024 ** 2, 1024 ** 3, 1024 ** 4, 1024 ** 5]) * pick([1, 1.005, 1.5, 0.999, 1023.995, 999.5, 1.05, 2.675, 10.125]);
    case 4: return 10 ** (rnd() * 330 - 10);
    case 5: return pick(['1KB', '1024', null, undefined, {}, true, [], '']);
    default: return Math.round(rnd() * 10 ** Math.floor(rnd() * 18)) / pick([1, 10, 100, 1000, 3]);
  }
}
const STR_OPT = ['', ',', '.', ' ', '_', "'", '\u00a0', '\ud800', '\u{1f600}', 'ab', undefined, null, 0, false, 5, NaN, {}];
const UNITS = ['', 'b', 'B', 'kb', 'KB', 'kB', 'Mb', 'gb', 'TB', 'pb', 'PB', 'xb', 'k', 'constructor', '__proto__',
  'toString', 'tostring', '\u212aB', '\u212ab', 'KB ', ' KB', undefined, null, 1, {}];
const DP = [undefined, 0, 1, 2, 3, 5, 20, 100, 101, -1, 2.7, -0.5, NaN, Infinity, null, '3', true];
function options() {
  if (rnd() < 0.15) return pick([undefined, null, 0, '', 'x', 5, true]);
  const o = {};
  if (rnd() < 0.4) o.thousandsSeparator = pick(STR_OPT);
  if (rnd() < 0.4) o.unitSeparator = pick(STR_OPT);
  if (rnd() < 0.4) o.decimalPlaces = pick(DP);
  if (rnd() < 0.3) o.fixedDecimals = pick([true, false, 1, 0, '', 'x', null]);
  if (rnd() < 0.5) o.unit = pick(UNITS);
  return o;
}
const PIECES = ['0', '1', '2', '5', '9', '12', '1024', '0.5', '.', '..', '+', '-', ' ', '  ', '\t', '\n', '\u00a0', '\ufeff',
  '\u2028', '\u0085', '\u3000', '\u180e', '\u200b', 'kb', 'KB', 'Kb', 'mb', 'MB', 'gb', 'tb', 'pb', 'PB', 'b', 'B', 'xb', 'e', 'e5',
  '0x', '0x1f', '\u212ab', '\u212aB', 'Infinity', 'NaN', '\uff11', '\u0663', '12345678901234567890123', '9'.repeat(320), '\ud800'];
function parseInput() {
  if (rnd() < 0.1) return pick([undefined, null, 5, -0, NaN, Infinity, {}, [], true]);
  let s = '';
  const k = 1 + Math.floor(rnd() * 5);
  for (let i = 0; i < k; i++) s += pick(PIECES);
  return s;
}
function show(f) {
  try {
    const v = f();
    if (typeof v === 'number') return Object.is(v, -0) ? 'num:-0' : 'num:' + String(v);
    return typeof v + ':' + JSON.stringify(v);
  } catch (e) {
    return 'throw:' + (e && e.constructor && e.constructor.name) + ':' + (e && e.message);
  }
}
const out = [];
for (let i = 0; i < n; i++) {
  const v = value(); const o = options(); const p = parseInput();
  out.push([show(() => bytes.format(v, o)), show(() => bytes.format(v)), show(() => bytes(v, o)),
    show(() => bytes.parse(p)), show(() => bytes(p))].join('|'));
}
process.stdout.write(out.join('\n') + '\n');
