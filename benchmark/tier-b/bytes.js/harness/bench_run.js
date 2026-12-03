// Time format() and parse() with the module at argv[2]. Prints name<TAB>ns/call.
'use strict';
const bytes = require(require('path').resolve(process.argv[2]));
let seed = 7;
const rnd = () => ((seed = (seed * 1103515245 + 12345) >>> 0) / 4294967296);
const nums = Array.from({ length: 20000 }, () => Math.floor(rnd() * 10 ** (rnd() * 15)));
const strs = nums.map((v, i) => [String(v), (v / 1024).toFixed(2) + 'KB', (v / 1048576).toFixed(1) + ' mb', '  ' + v][i % 4]);
function best(fn, items) {
  let b = Infinity;
  for (let r = 0; r < 9; r++) {
    const t0 = process.hrtime.bigint();
    for (let i = 0; i < items.length; i++) fn(items[i]);
    b = Math.min(b, Number(process.hrtime.bigint() - t0));
  }
  return (b / items.length).toFixed(0);
}
const opts = { thousandsSeparator: ',', unitSeparator: ' ' };
console.log('format(n)\t' + best((v) => bytes.format(v), nums));
console.log('format(n, separators)\t' + best((v) => bytes.format(v, opts), nums));
console.log('format(n, unit: KB, 3 places)\t' + best((v) => bytes.format(v, { unit: 'KB', decimalPlaces: 3 }), nums));
console.log('parse(string)\t' + best((s) => bytes.parse(s), strs));
