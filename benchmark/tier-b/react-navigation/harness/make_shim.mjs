// Copy @react-navigation/core and /routers sources (tests included) to <out>.
// Unless --upstream is given, patch the two leaf modules so they call the
// Rust addon: getPatternParts() and queryString's parse()/stringify(). The
// originals stay, renamed, and run for inputs the Rust side does not take.
// usage: node make_shim.mjs <react-navigation repo> <addon .so> <out> [--upstream]
import fs from 'node:fs';
import path from 'node:path';

const [repo, addon, out, flag] = process.argv.slice(2);
fs.rmSync(out, {recursive: true, force: true});
for (const pkg of ['core', 'routers']) {
  fs.cpSync(path.join(repo, 'packages', pkg, 'src'), path.join(out, pkg, 'src'), {recursive: true});
}
if (flag === '--upstream') process.exit(0);
const src = path.join(out, 'core', 'src');
fs.copyFileSync(addon, path.join(src, 'rn_linking_rs.node'));

const load = `
// --- port-to-rust shim ---
// eslint-disable-next-line @typescript-eslint/no-require-imports
const _rsAddon = require('./rn_linking_rs.node');
// With RN_RS_COUNT set (the differential test), count the calls Rust served,
// so the harness can show the shim really used it. Off for benchmarks.
// Results come back in this array (grown when a call asks for more).
let _out = new Int32Array(1024);
const _rs = !process.env.RN_RS_COUNT ? _rsAddon : new Proxy(_rsAddon, {
  get: (t, k) => (...a: unknown[]) => {
    (globalThis as Record<string, number>).__rnRsHits = ((globalThis as Record<string, number>).__rnRsHits ?? 0) + 1;
    return t[k](...a);
  },
});
`;

function patch(file, decls, wrapper) {
  const p = path.join(src, file);
  let code = fs.readFileSync(p, 'utf8');
  for (const name of decls) {
    const decl = `export function ${name}(`;
    if (!code.includes(decl)) throw new Error(`${name} not found in ${file}`);
    code = code.replace(decl, `function _js_${name}(`);
  }
  fs.writeFileSync(p, code + load + wrapper);
}

patch('getPatternParts.tsx', ['getPatternParts'], `
export function getPatternParts(path: string): PatternPart[] {
  // Error messages quote the path: keep lone surrogates on the JS side.
  if (typeof path !== 'string' || !path.isWellFormed()) return _js_getPatternParts(path);
  let n: number;
  try {
    while ((n = _rs.getPatternParts(path, _out)) < 0) _out = new Int32Array(_out[0]);
  } catch (e) {
    throw new Error((e as Error).message);
  }
  const raw = _out;
  // five ints per part: segment start/length, name and pattern lengths, flags
  const parts: PatternPart[] = [];
  for (let i = 0; i < n; i += 5) {
    const start = raw[i];
    const part: PatternPart = { segment: path.slice(start, start + raw[i + 1]) };
    const nameLen = raw[i + 2];
    const patternLen = raw[i + 3];
    const flags = raw[i + 4];
    if (nameLen >= 0) part.name = path.slice(start + 1, start + 1 + nameLen);
    if (patternLen >= 0) {
      const at = start + 2 + nameLen;
      part.pattern = path.slice(at, at + patternLen);
    }
    if (flags & 1) part.optional = true;
    if (flags & 6) part.repeat = flags & 2 ? 'zero-or-more' : 'one-or-more';
    parts.push(part);
  }
  return parts;
}
`);

patch('queryString.ts', ['parse', 'stringify'], `
export function parse(query: string): Record<string, QueryValue> {
  if (typeof query !== 'string') return _js_parse(query);
  const params: Record<string, QueryValue> = Object.create(null);
  let text: string | null;
  while ((text = _rs.parse(query, _out)) === null) _out = new Int32Array(_out[0]);
  // _out: entry count, then per entry: value count, key length, value
  // lengths (-1: no '='); text: every key and value, concatenated
  const o = _out;
  let at = 0;
  let j = 1;
  for (let e = o[0]; e > 0; e--) {
    const count = o[j];
    const key = text.slice(at, (at += o[j + 1]));
    j += 2;
    const values: (string | null)[] = [];
    for (let v = 0; v < count; v++, j++) {
      values.push(o[j] < 0 ? null : text.slice(at, (at += o[j])));
    }
    params[key] = count === 1 ? values[0] : values;
  }
  return params;
}

export function stringify(params: Record<string, string | string[] | null>): string {
  const keys: string[] = [];
  const values: (string | string[] | null)[] = [];
  for (const [key, value] of Object.entries(params)) {
    if (Array.isArray(value)) {
      const items: string[] = [];
      let strings = true;
      // forEach, like the original: holes are skipped
      value.forEach((item) => {
        if (typeof item === 'string') items.push(item);
        else strings = false;
      });
      if (!strings) return _js_stringify(params);
      keys.push(key);
      values.push(items);
    } else if (value === null || typeof value === 'string') {
      keys.push(key);
      values.push(value);
    } else {
      return _js_stringify(params);
    }
  }
  const result = _rs.stringify(keys, values);
  // null: a lone surrogate; the original throws its URIError
  return result === null ? _js_stringify(params) : result;
}
`);
console.log('shim: ' + out);
