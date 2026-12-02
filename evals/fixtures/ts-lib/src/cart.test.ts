import { test } from 'node:test';
import assert from 'node:assert/strict';
import { total, sortLabels } from './cart.ts';

test('total uses float summation', () => {
  assert.equal(total(['0.1', '0.2']), '0.30 USD');
});

test('default sort is lexicographic', () => {
  assert.deepEqual(sortLabels(['10', '9', '1']), ['1', '10', '9']);
});
