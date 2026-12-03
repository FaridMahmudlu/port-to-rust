// Differential driver: copied into core/src/__tests__/ of the upstream copy
// and of the shim; both run under the same jest/babel setup and write one
// JSON line per case to $DIFF_OUT. env: DIFF_N, DIFF_SEED, DIFF_OUT
import fs from 'node:fs';

import { test } from '@jest/globals';

import { getPatternParts } from '../getPatternParts';
import * as queryString from '../queryString';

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
const ch = (c: number) => String.fromCharCode(c);
const many = (atoms: readonly string[], max: number) =>
  Array.from({ length: int(max + 1) }, () => pick(atoms)).join('');

const SURR = [ch(0xd83d) + ch(0xde00), ch(0xd800), ch(0xdfff)];
const PATTERN_ATOMS = [
  '/', '/', '/', ':', ':', ':id', ':name', 'users', 'a', '(', ')', '(\\d+)', '([a-z]+)', '?', '*', '+',
  '\\', '\\(', '\\)', '[', ']', '[)]', '(\\))', ':r(', ':s([', ')/', '.', '-', '_', ch(0xe9), ...SURR, '((', '))', '*/', '+/', ':a*', ':b+', ':c?',
];
const WS = [' ', '\t', '\n', ch(0xa0), ch(0x85), ch(0xfeff), ch(0x3000), ch(0x2028), ch(0x180e)];
const QUERY_ATOMS = [
  'a', 'b', 'key', '=', '=', '&', '&', '+', '?', '#', '%', '%2', '%20', '%41', '%e2%82%ac', '%E2%82%AC', '%C3%A9',
  '%C3', '%E2%82', '%ED%A0%80', '%F0%9F%98%80', '%F4%90%80%80', '%C0%AF', '%FF', '%zz', '%25', '%2B', '%26',
  '%3D', ch(0xe9), '__proto__', 'constructor', '0', '1', '42', ...SURR, ...WS,
];
const STR_ATOMS = ['a', 'Z', '0', '9', '_', '.', '~', '-', ' ', '!', "'", '(', ')', '*', '%', '&', '=', '+', '/',
  '?', '#', ch(0xe9), ch(0x20ac), ...SURR, '__proto__', '1', '01'];

function params(): Record<string, unknown> {
  const o: Record<string, unknown> = {};
  for (let i = int(5); i > 0; i--) {
    const key = many(STR_ATOMS, 3);
    const k = int(12);
    if (k < 5) o[key] = many(STR_ATOMS, 4);
    else if (k < 7) o[key] = null;
    else if (k < 10) {
      const arr: unknown[] = Array.from({ length: int(4) }, () => (int(10) === 0 ? null : many(STR_ATOMS, 3)));
      if (int(6) === 0) delete arr[0]; // a hole: forEach skips it
      o[key] = arr;
    } else o[key] = pick([42, undefined, true, 1.5]);
  }
  return o;
}

const errorOf = (e: unknown) => `${(e as Error).constructor.name}: ${(e as Error).message}`;
const run = (f: () => unknown) => {
  try {
    return { ok: f() };
  } catch (e) {
    return { err: errorOf(e) };
  }
};
const show = (v: unknown): unknown =>
  v === null || typeof v !== 'object'
    ? v
    : Array.isArray(v)
      ? v.map(show)
      : { proto: Object.getPrototypeOf(v) === null ? 'null' : 'object', entries: Object.entries(v).map(([k, x]) => [k, show(x)]) };

test('differential cases', () => {
  const lines: string[] = [];
  for (let i = 0; i < N; i++) {
    const k = int(3);
    if (k === 0) {
      const path = many(PATTERN_ATOMS, 8);
      lines.push(JSON.stringify({ i, f: 'getPatternParts', path, r: show(run(() => getPatternParts(path))) }));
    } else if (k === 1) {
      const q = many(QUERY_ATOMS, 10);
      lines.push(JSON.stringify({ i, f: 'parse', q, r: show(run(() => queryString.parse(q))) }));
    } else {
      const p = params();
      lines.push(JSON.stringify({ i, f: 'stringify', p: show(p), r: run(() => queryString.stringify(p as never)) }));
    }
  }
  lines.push(JSON.stringify({ rs_hits: (globalThis as Record<string, number>).__rnRsHits ?? 0 }));
  fs.writeFileSync(process.env.DIFF_OUT ?? 'diff_out.jsonl', lines.join('\n') + '\n');
}, 600_000);
