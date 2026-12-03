// Speed probe: copied into core/src/__tests__/ of the upstream copy and the
// shim. Writes "case<TAB>ns" lines to $BENCH_OUT (best of 7, after warm-up).
import fs from 'node:fs';

import { test } from '@jest/globals';

import { getPatternParts } from '../getPatternParts';
import * as queryString from '../queryString';

const CASES: [string, () => unknown][] = [
  ['getPatternParts short (users/:id)', () => getPatternParts('users/:id')],
  ['getPatternParts long (regex, optional, repeat)', () =>
    getPatternParts('/org/:org([a-z0-9-]+)/repos/:repo/tree/:branch?/files/:path+')],
  ['parse short (?a=1&b=2)', () => queryString.parse('?a=1&b=2')],
  ['parse 20 params, encoded', () => queryString.parse(
    Array.from({ length: 20 }, (_, i) => `key${i}=value%20${i}%E2%82%AC&tag=x+y`).join('&'))],
  ['parse malformed (partial decode)', () => queryString.parse('?q=100%&name=%E2%82%AC%zz&a=%C3')],
  ['stringify 3 params', () => queryString.stringify({ a: '1', b: 'hello world', c: null })],
  ['stringify 20 params, unicode', () => queryString.stringify(
    Object.fromEntries(Array.from({ length: 20 }, (_, i) => [`k${i}`, `café ${i}`])))],
];

test('bench', () => {
  const out: string[] = [];
  for (const [name, f] of CASES) {
    for (let i = 0; i < 50_000; i++) f();
    let best = Infinity;
    for (let r = 0; r < 7; r++) {
      const n = 50_000;
      const t = process.hrtime.bigint();
      for (let i = 0; i < n; i++) f();
      best = Math.min(best, Number(process.hrtime.bigint() - t) / n);
    }
    out.push(`${name}\t${best.toFixed(0)}`);
  }
  fs.writeFileSync(process.env.BENCH_OUT ?? 'bench.tsv', out.join('\n') + '\n');
}, 600_000);
