// Whole bigint inputs are preserved or rejected before any rounding occurs.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load, STATUS, UncertainError } from '../js/uncertain.js';

const bytes = await readFile(new URL('../../target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm', import.meta.url));
const api = await load(bytes);

test('inexact bigint names the input and has the C error kind', () => {
  for (const value of [2n ** 53n + 1n, -(2n ** 53n + 1n), 2n ** 63n - 1n, 2n ** 100n + 1n, 2n ** 1024n]) {
    assert.throws(() => api.exact(value), (error) => error instanceof UncertainError &&
      error.status === STATUS.INEXACT_INTEGER && error.statusName === 'inexact_integer' &&
      error.message.includes(String(value)));
  }
});

test('exact bigint and number values have zero uncertainty', () => {
  for (const value of [0n, -(2n ** 31n), 2n ** 31n - 1n, 2n ** 53n, 2n ** 53n + 2n, -(2n ** 63n), 2n ** 100n, 1.5, Infinity, NaN]) {
    const result = api.exact(value);
    try {
      assert.equal(result.nominal(), Number(value));
      if (typeof value === 'bigint') assert.equal(BigInt(result.nominal()), value);
      assert.equal(result.stdDev(), 0);
    } finally { result.free(); }
  }
});
