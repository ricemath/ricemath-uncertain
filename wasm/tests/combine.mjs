// Weighted mean and consistency through the wasm module: replay of tests/fixtures/combine.json
// (read in place) with the tolerance of the fixture header, and invalid inputs.
// Run: node --test wasm/tests/combine.mjs (the module is built by the gate first).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { UncertainError, load } from '../js/uncertain.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasmPath = process.env.WASM ?? `${root}target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm`;
const fixture = JSON.parse(readFileSync(`${root}tests/fixtures/combine.json`, 'utf8'));
const nums = (list) => list.map(Number);
const tol = fixture.header.tolerance_rel;
const close = (got, want, what) => {
  const ok = want === 0 ? Math.abs(got) <= tol : Math.abs(got - want) <= tol * Math.abs(want);
  assert.ok(ok, `${what}: ${got} vs ${want}`);
};
const checkStats = (c, r) => {
  close(r.mean, Number(c.mean), `${c.name} mean`);
  close(r.uInternal, Number(c.u_internal), `${c.name} u_internal`);
  close(r.chi2, Number(c.chi2), `${c.name} chi2`);
  assert.equal(r.dof, c.dof, c.name);
  close(r.birgeRatio, Number(c.birge_ratio), `${c.name} birge`);
  close(r.uExternal, Number(c.u_external), `${c.name} u_external`);
};
const status = (f) => {
  try { f(); } catch (e) { assert.ok(e instanceof UncertainError); return e.statusName; }
  return 'none';
};

test('every case of the reference file is within its tolerance', async () => {
  const api = await load(readFileSync(wasmPath));
  let plain = 0, corr = 0;
  for (const c of fixture.cases) {
    const x = nums(c.x);
    if (c.kind === 'plain') {
      plain++;
      const u = nums(c.u);
      checkStats(c, api.weightedMean(x, u));
      close(api.weightedMeanScaled(x, u).uExternal, Number(c.u_scaled), `${c.name} u_scaled`);
      const w = api.weightsOfMean(u);
      nums(c.weights).forEach((want, i) => close(w[i], want, `${c.name} weight`));
    } else {
      corr++;
      const n = x.length, cov = nums(c.cov);
      const rows = Array.from({ length: n }, (_, i) => cov.slice(i * n, (i + 1) * n));
      checkStats(c, api.weightedMeanCorrelated(x, rows));
    }
  }
  assert.deepEqual([plain, corr], [40, 20]);
});

test('agreesWithin follows the Rust test and weightedMeanOf keeps the shared sources', async () => {
  const api = await load(readFileSync(wasmPath));
  assert.equal(api.agreesWithin(10, 1, 12, 1, 0, 2), true);
  assert.equal(api.agreesWithin(10, 1, 12, 1, 0, 1), false);
  assert.equal(api.agreesWithin(10, 1, 10.5, 1, 0.9, 1), false);
  assert.equal(api.agreesWithin(10, 1, 10.5, 1, 0, 1), true);
  const a = api.create(10, 1), b = api.create(12, 2);
  const { mean, stats } = api.weightedMeanOf([a, b]);
  assert.ok(Math.abs(mean.nominal() - 10.4) < 1e-12);
  assert.ok(Math.abs(mean.stdDev() - stats.uInternal) < 1e-12);
  assert.ok(api.correlation(mean, a) > 0);
  // d mean / d a is the weight of a: 0.8.
  assert.ok(Math.abs(api.derivative(mean, a) - 0.8) < 1e-12);
  const c = a.add(api.exact(1));
  assert.equal(status(() => api.weightedMeanOf([a, c])), 'combine_not_positive_definite');
  assert.equal(status(() => api.weightedMeanOf([])), 'combine_empty');
  assert.equal(status(() => api.derivative(a, mean)), 'not an input');
  [a, b, mean, c].forEach((v) => v.free());
});

test('invalid input throws UncertainError with the status of the C library', async () => {
  const api = await load(readFileSync(wasmPath));
  assert.equal(status(() => api.weightedMean([], [])), 'combine_empty');
  assert.equal(status(() => api.weightedMean([1], [1, 2])), 'dimension_mismatch');
  assert.equal(status(() => api.weightedMean([1, 2], [1, 0])), 'combine_invalid_uncertainty');
  assert.equal(status(() => api.weightedMeanScaled([1, NaN], [1, 1])), 'combine_non_finite');
  assert.equal(status(() => api.weightedMeanCorrelated([1, 2], [[1]])), 'dimension_mismatch');
  assert.equal(status(() => api.weightedMeanCorrelated([1, 1], [[1, 1], [1, 1]])), 'combine_not_positive_definite');
  assert.equal(status(() => api.weightsOfMean([1, -1])), 'combine_invalid_uncertainty');
  assert.equal(status(() => api.agreesWithin(1, 0, 1, 1, 0, 1)), 'combine_invalid_uncertainty');
  assert.equal(status(() => api.agreesWithin(NaN, 1, 1, 1, 0, 1)), 'combine_non_finite');
});
