// Throughput benchmark of the original, mirroring rust/examples/bench.rs.
import { pathToFileURL } from 'node:url';
const { parse, format } = await import(pathToFileURL(process.argv[2]).href);
const inputs = ['1d', '10h', '2.5 hrs', '-3 days', '100', '1y', '53 milliseconds', 'foo'];
const nums = [100, 60000, 3600000, -86400000, 1.5e11, 999];
for (let r = 0; r < 3; r++) {
  let t = process.hrtime.bigint(); let acc = 0;
  for (let i = 0; i < 1e6; i++) acc += Math.max(parse(inputs[i % inputs.length]) || 0, 0);
  const p = Number(process.hrtime.bigint() - t) / 1e6;
  t = process.hrtime.bigint(); let len = 0;
  for (let i = 0; i < 1e6; i++) len += format(nums[i % nums.length], { long: i % 2 === 0 }).length;
  const f = Number(process.hrtime.bigint() - t) / 1e6;
  console.log(`node  parse: ${p.toFixed(0)} ns/op   format: ${f.toFixed(0)} ns/op   (${acc} ${len})`);
}
