# Fixture: ts-lib

Tiny TypeScript library used to evaluate the skill. Traps: `parseFloat` leniency,
`toFixed` rounding, string-literal union types, optional properties, default
`Array.prototype.sort()` ordering, thrown `Error` messages.

Test: `npm test` (Node 22+, uses `--experimental-strip-types`).
