// Whole numbers through the wasm module: a bigint goes in exactly or is refused (rule LIB-NUM-04).
// Run: node --test wasm/tests/whole_numbers.mjs (the module is built by the gate first).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { UncertainError, load } from '../js/uncertain.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasmPath = process.env.WASM ?? `${root}target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm`;

test('2^53 is exact and 2^53 + 1 is refused', async () => {
  const api = await load(readFileSync(wasmPath));
  const x = api.exact(2n ** 53n);
  assert.equal(x.nominal(), 2 ** 53);
  assert.equal(x.stdDev(), 0);
  x.free();
  for (const v of [2n ** 53n + 1n, -(2n ** 53n + 1n), 2n ** 63n - 1n, 2n ** 64n]) {
    assert.throws(() => api.exact(v), (e) => e instanceof UncertainError && e.statusName === 'inexact_integer');
  }
  api.exact(1.5).free();
});
