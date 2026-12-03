// Time camelCase() with the module at argv[2]. Prints name<TAB>ns/call.
import path from 'node:path';
import {pathToFileURL} from 'node:url';

const camelCase = (await import(pathToFileURL(path.resolve(process.argv[2], 'index.js')))).default;
const sets = {
	'short ascii (foo-bar)': ['foo-bar', 'foo_bar_baz', 'Foo Bar', '--foo.bar', 'b2b_registration', 'x'],
	'mixed case (XMLHttpRequest)': ['XMLHttpRequest', 'fooBAR-baz', 'iOSVersion2Name', 'GET_USER_ID', 'Sub-Category'],
	'long sentence (120 chars)': ['the quick brown fox jumps over the lazy dog and keeps running past the old mill until night falls on the quiet valley'],
	'unicode words': ['привет-мир', 'ΟΔΟΣ-οδός', 'straße_groß', 'café-au-lait', '日本語-テキスト'],
};
for (const [name, items] of Object.entries(sets)) {
	let best = Infinity;
	for (let r = 0; r < 9; r++) {
		const t0 = process.hrtime.bigint();
		for (let i = 0; i < 20_000; i++) for (const s of items) camelCase(s);
		best = Math.min(best, Number(process.hrtime.bigint() - t0));
	}
	console.log(`${name}\t${(best / (20_000 * items.length)).toFixed(0)}`);
}
