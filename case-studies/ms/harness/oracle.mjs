// Oracle for the original `ms` package. Reads one JSON request per line on stdin,
// prints one result line per request:
//   num <String(result)> | str <result> | err <error message>
// Request: {"fn": "parse"|"parseStrict"|"format"|"ms", "arg": <string>, "num": "<JS number literal>", "long": bool}
// Usage: node --experimental-strip-types oracle.mjs <path-to-ms/src/index.ts>
import { createInterface } from 'node:readline';
import { pathToFileURL } from 'node:url';

const lib = await import(pathToFileURL(process.argv[2]).href);
const out = [];
const rl = createInterface({ input: process.stdin, crlfDelay: Infinity });
for await (const line of rl) {
  if (!line) continue;
  const req = JSON.parse(line);
  const arg = 'num' in req ? Number(req.num) : req.arg;
  const opts = 'long' in req ? { long: req.long } : undefined;
  let res;
  try {
    res = req.fn === 'ms' ? lib.ms(arg, opts)
      : req.fn === 'format' ? lib.format(arg, opts)
      : lib[req.fn](arg);
    out.push(typeof res === 'number' ? `num ${String(res)}` : `str ${res}`);
  } catch (e) {
    out.push(`err ${e.message}`);
  }
}
process.stdout.write(out.join('\n') + '\n');
