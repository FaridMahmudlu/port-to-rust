// Build the strangler shim: upstream's index.js, unchanged, with format() and
// parse() rebound to the Rust addon. Arguments of the types bytes.js documents
// go to Rust; anything else goes to the original functions, kept as they are.
// usage: node make_shim.js <upstream dir> <addon .so> <out dir>
'use strict';
const fs = require('fs');
const path = require('path');
const [src, addon, out] = process.argv.slice(2);
fs.mkdirSync(out, { recursive: true });
for (const f of ['index.js', 'package.json']) fs.copyFileSync(path.join(src, f), path.join(out, f));
fs.copyFileSync(addon, path.join(out, 'bytes_rs.node'));
fs.appendFileSync(path.join(out, 'index.js'), `
// --- port-to-rust shim ---
var _rs = require('./bytes_rs.node');
var _jsFormat = format;
var _jsParse = parse;

function _str(v) { return v === undefined || v === null || v === '' || v === false || v === 0 || typeof v === 'string'; }

format = function format(value, options) {
  if (typeof value !== 'number') return _jsFormat(value, options);
  if (options !== undefined && options !== null && typeof options !== 'object') return _jsFormat(value, options);
  var ts = options && options.thousandsSeparator;
  var us = options && options.unitSeparator;
  var dp = options ? options.decimalPlaces : undefined;
  var fd = Boolean(options && options.fixedDecimals);
  var un = options && options.unit;
  if (!_str(ts) || !_str(us) || !_str(un) || (dp !== undefined && typeof dp !== 'number')) {
    return _jsFormat(value, options);
  }
  try {
    return _rs.format(value, ts || null, us || null, dp, fd, un || null);
  } catch (e) {
    if (e && e.message === 'RangeError') throw new RangeError('toFixed() digits argument must be between 0 and 100');
    throw e;
  }
};

parse = function parse(val) {
  if (typeof val === 'number' && !isNaN(val)) return val;
  if (typeof val !== 'string') return null;
  return _rs.parse(val);
};

module.exports.format = format;
module.exports.parse = parse;
`);
console.log('shim: ' + out);
