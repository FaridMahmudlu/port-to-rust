// Build the strangler shim: upstream's index.js with its default export
// renamed to _jsCamelCase, plus a new default export that sends root-casing
// calls to the Rust addon. usage: node make_shim.mjs <upstream dir> <addon .so> <out dir>
import fs from 'node:fs';
import path from 'node:path';

const [src, addon, out] = process.argv.slice(2);
fs.mkdirSync(out, {recursive: true});
for (const f of ['package.json', 'test.js']) fs.copyFileSync(path.join(src, f), path.join(out, f));
fs.copyFileSync(addon, path.join(out, 'camelcase_rs.node'));
const code = fs.readFileSync(path.join(src, 'index.js'), 'utf8');
const decl = 'export default function camelCase(input, options) {';
if (!code.includes(decl)) throw new Error('default export not found');
fs.writeFileSync(path.join(out, 'index.js'), code.replace(decl, 'function _jsCamelCase(input, options) {') + `
// --- port-to-rust shim ---
import {createRequire as _createRequire} from 'node:module';
const _rs = _createRequire(import.meta.url)('./camelcase_rs.node');

// Root casing only: these languages have their own case rules in V8 (ICU).
const _special = new Set(['tr', 'az', 'lt', 'el']);
const _rootLanguage = locale => {
	try {
		const list = Intl.getCanonicalLocales(locale);
		if (list.length === 0) return _defaultIsRoot; // [] means the default locale
		return list.every(l => !_special.has(new Intl.Locale(l).language));
	} catch {
		return false;
	}
};
let _defaultIsRoot = false;
_defaultIsRoot = _rootLanguage(new Intl.DateTimeFormat().resolvedOptions().locale);

export default function camelCase(input, options) {
	if (!(typeof input === 'string' || Array.isArray(input))) {
		return _jsCamelCase(input, options);
	}
	// Spread once here; the fallback gets the spread copy (no getter runs twice).
	const o = {pascalCase: false, preserveConsecutiveUppercase: false, capitalizeAfterNumber: true, ...options};
	const root = o.locale === false || (o.locale === undefined ? _defaultIsRoot : (typeof o.locale === 'string' || Array.isArray(o.locale)) && _rootLanguage(o.locale));
	let arg = input;
	if (Array.isArray(input)) {
		arg = [];
		let strings = true;
		input.forEach(element => { // forEach skips holes, as map + filter do
			strings &&= typeof element === 'string';
			arg.push(element);
		});
		if (!strings) return _jsCamelCase(input, o);
	}
	if (!root) return _jsCamelCase(input, o);
	return _rs.camelCase(arg, Boolean(o.pascalCase), Boolean(o.preserveConsecutiveUppercase), Boolean(o.capitalizeAfterNumber));
}
`);
console.log('shim: ' + out);
