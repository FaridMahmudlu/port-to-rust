// Print camelCase() results for seeded random inputs and options. Run against
// upstream and against the shim; outputs must be identical.
// usage: node diff_driver.mjs <module dir> N SEED
import path from 'node:path';
import {pathToFileURL} from 'node:url';

const camelCase = (await import(pathToFileURL(path.resolve(process.argv[2], 'index.js')))).default;
const n = Number(process.argv[3]);
let seed = Number(process.argv[4]) >>> 0;
function rnd() { // mulberry32
	seed = (seed + 0x6D_2B_79_F5) >>> 0;
	let t = seed;
	t = Math.imul(t ^ (t >>> 15), t | 1);
	t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
	return ((t ^ (t >>> 14)) >>> 0) / 4_294_967_296;
}
const pick = a => a[Math.floor(rnd() * a.length)];
const cp = (...c) => String.fromCodePoint(...c);

const PIECES = [
	'a', 'b', 'x', 'A', 'B', 'X', 'foo', 'Bar', 'BAZ', 'fooBar', 'FOOBar', 'XMLHttp', 'iOS', 'ID', 'id',
	'0', '1', '2', '42', '2b', 'b2', cp(0x663), cp(0xFF11), cp(0x96A), cp(0x1D7CE), cp(0xB2), cp(0x216B), cp(0x217B),
	' ', '-', '_', '.', '__', '--', '-_-', '._', ' - ', '$', '$_', '_$',
	'\t', '\n', cp(0xA0), cp(0xFEFF), cp(0x2028), cp(0x3000), cp(0x85), cp(0x180E), cp(0x200B),
	cp(0x3A3), cp(0x3C3), cp(0x3C2), cp(0x39F, 0x394, 0x39F, 0x3A3), cp(0x3B1, 0x3A3), cp(0x3A3, 0x3B1),
	cp(0xDF), cp(0x1E9E), cp(0x130), cp(0x131), 'i', 'I', cp(0x1C5), cp(0x1C4), cp(0x1C6), cp(0x149), cp(0xFB00),
	cp(0x301), cp(0x308), cp(0x345), cp(0x1D400), cp(0x10400), cp(0x10428), cp(0x1F600), cp(0x4E2D), cp(0x10D0), cp(0x1C90),
	'\uD800', '\uDFFF', 'caf' + cp(0xE9), 'cafe' + cp(0x301),
];
const LOCALES = [undefined, undefined, false, false, 'en', 'en-US', 'de', 'tr', 'TR', 'az', 'lt', 'el', 'tr-TR',
	['en', 'de'], ['tr', 'en'], [], 'x', 'not a locale', 123, null];
const FLAGS = [undefined, true, false, 1, 0, '', 'yes', null];

function input() {
	const word = () => Array.from({length: Math.floor(rnd() * 6)}, () => pick(PIECES)).join('');
	const r = rnd();
	if (r < 0.04) return pick([123, null, undefined, {}, Symbol.iterator]);
	if (r < 0.15) {
		const a = Array.from({length: Math.floor(rnd() * 4)}, word);
		if (rnd() < 0.2) a.length += 2; // holes
		if (rnd() < 0.1) a.push(5);
		return a;
	}
	return word();
}
function options() {
	const r = rnd();
	if (r < 0.2) return undefined;
	const o = {};
	if (rnd() < 0.4) o.pascalCase = pick(FLAGS);
	if (rnd() < 0.4) o.preserveConsecutiveUppercase = pick(FLAGS);
	if (rnd() < 0.4) o.capitalizeAfterNumber = pick(FLAGS);
	if (rnd() < 0.4) o.locale = pick(LOCALES);
	return o;
}
function show(f) {
	try {
		return JSON.stringify(f());
	} catch (error) {
		return 'throw:' + error.constructor.name + ':' + error.message;
	}
}
const out = [];
for (let i = 0; i < n; i++) {
	const s = input();
	const o = options();
	out.push(show(() => camelCase(s, o)) + '|' + show(() => camelCase(s)));
}
process.stdout.write(out.join('\n') + '\n');
