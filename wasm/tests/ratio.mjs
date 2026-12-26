// Ratio interval through the wasm module: replay of tests/fixtures/ratio.json (read in place) with
// the tolerance of its header, the absent form of a limit, shared inputs and invalid input.
// Run: node --test wasm/tests/ratio.mjs (the module is built by the gate first).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { RATIO_KIND, RatioError, load } from '../js/uncertain.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasmPath = process.env.WASM ?? `${root}target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm`;
const fixture = JSON.parse(readFileSync(`${root}tests/fixtures/ratio.json`, 'utf8'));
const keys = { Bounded: ['lower', 'upper'], Outside: ['atMost', 'atLeast'], AtMost: ['atMost'], AtLeast: ['atLeast'], Unlimited: [] };
const all = ['lower', 'upper', 'atMost', 'atLeast'];
const wanted = (c) => (c.kind === 'Bounded' ? [c.lower, c.upper] : c.kind === 'Outside' ? [c.at_most, c.at_least]
  : c.kind === 'Unlimited' ? [] : [c.x]).map(Number);

test('every oracle row: the kind is equal and the limits agree within the tolerance', async () => {
  const api = await load(readFileSync(wasmPath));
  const tol = fixture.header.tolerance_rel_f64;
  assert.equal(fixture.cases.length, 413);
  for (const c of fixture.cases) {
    const got = api.ratioInterval(Number(c.a), Number(c.u_a), Number(c.b), Number(c.u_b), Number(c.correlation), Number(c.k));
    assert.equal(got.kind, c.kind, c.name);
    const want = wanted(c), have = keys[c.kind].map((key) => got[key]);
    const scale = Math.max(0, ...want.map(Math.abs));
    have.forEach((g, i) => assert.ok(Math.abs(g - want[i]) <= tol * scale, `${c.name}: ${g} vs ${want[i]}`));
    // A limit that does not exist is null, never a number.
    for (const key of all.filter((key) => !keys[c.kind].includes(key))) assert.equal(got[key], null, `${c.name} ${key}`);
  }
});

test('kinds Outside and Unlimited show the kind and no bounded range', async () => {
  const api = await load(readFileSync(wasmPath));
  const outside = api.ratioInterval(10, 0.5, 4, 2.4, 0, 1.96);
  assert.equal(outside.kind, RATIO_KIND.Outside);
  assert.equal(outside.lower, null);
  assert.equal(outside.upper, null);
  assert.ok(outside.atMost < 0 && outside.atLeast > 0);
  const unlimited = api.ratioInterval(1, 1, 1, 1, 0, 1.96);
  assert.deepEqual(unlimited, { kind: 'Unlimited', lower: null, upper: null, atMost: null, atLeast: null });
});

test('two uncertain values with a shared input use their correlation', async () => {
  const api = await load(readFileSync(wasmPath));
  const x = api.create(10, 0.5);
  const same = api.ratioIntervalOf(x, x, 1.96);
  assert.equal(same.kind, 'Bounded');
  assert.ok(Math.abs(same.lower - 1) < 1e-12 && Math.abs(same.upper - 1) < 1e-12);
  const a = api.create(10, 0.5), b = api.create(4, 0.8);
  const plain = api.ratioInterval(10, 0.5, 4, 0.8, 0, 1.96), of = api.ratioIntervalOf(a, b, 1.96);
  assert.equal(of.kind, plain.kind);
  assert.ok(Math.abs(of.lower - plain.lower) < 1e-12 && Math.abs(of.upper - plain.upper) < 1e-12);
});

test('invalid input throws RatioError with the Rust status', async () => {
  const api = await load(readFileSync(wasmPath));
  const status = (...args) => assert.throws(() => api.ratioInterval(...args), RatioError);
  status(Number.NaN, 1, 1, 1, 0, 2);
  status(1, -1, 1, 1, 0, 2);
  status(1, 1, 1, 1, 2, 2);
  status(1, 1, 1, 1, 0, 0);
  status(1, 1, 0, 0, 0, 2);
  assert.throws(() => api.ratioInterval(1, 1, 0, 0, 0, 2), (e) => e.statusName === 'zero_denominator' && e.status === 5);
});
