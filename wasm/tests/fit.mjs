// Fits of data with uncertainties through the wasm module: replay of tests/fixtures/fit.json
// (read in place) with the tolerance of the fixture header, and invalid inputs.
// Run: node --test wasm/tests/fit.mjs (the module is built by the gate first).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { FitError, load } from '../js/uncertain.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasmPath = process.env.WASM ?? `${root}target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm`;
const fixture = JSON.parse(readFileSync(`${root}tests/fixtures/fit.json`, 'utf8'));
const nums = (list) => list.map(Number);
const rel = (got, want) => {
  const scale = Math.max(...want.map(Math.abs));
  return Math.max(...want.map((w, i) => Math.abs(got[i] - w) / scale));
};

test('every case of the reference file is within its tolerance', async () => {
  const api = await load(readFileSync(wasmPath));
  const tol = fixture.header.tolerance_rel;
  assert.equal(fixture.cases.length, 7);
  for (const c of fixture.cases) {
    const [x, y] = [nums(c.x), nums(c.y)];
    const rows = (flat, width) => Array.from({ length: flat.length / width }, (_, i) => flat.slice(i * width, (i + 1) * width));
    const wantP = nums(c.params), p = wantP.length;
    let r;
    if (c.kind === 'weighted_line') r = api.fitLineWeighted(x, y, nums(c.sy));
    else if (c.kind === 'york') r = api.fitLineYork(x, y, nums(c.sx), nums(c.sy), { rho: nums(c.rho) });
    else if (c.kind === 'polynomial') r = api.fitPolynomial(x, y, nums(c.sy), c.degree);
    else if (c.kind === 'linear_model') r = api.fitLinearModel(rows(nums(c.design), p), y, nums(c.sy));
    else if (c.kind === 'gls') r = api.fitGls(rows(nums(c.design), p), y, rows(nums(c.covy), y.length));
    else assert.fail(`kind ${c.kind}`);
    assert.equal(r.dof, c.dof, c.name);
    assert.ok(rel(r.params, wantP) <= tol, `${c.name} params`);
    assert.ok(rel(r.cov.flat(), nums(c.cov)) <= tol, `${c.name} cov`);
    assert.ok(rel([r.chi2], [Number(c.chi2)]) <= tol, `${c.name} chi2`);
  }
});

test('invalid input throws FitError and other functions work', async () => {
  const api = await load(readFileSync(wasmPath));
  const x = [0, 1, 2], y = [1, 3, 5.1], sy = [0.1, 0.1, 0.1];
  const status = (f) => { try { f(); } catch (e) { assert.ok(e instanceof FitError); return e.statusName; } return 'none'; };
  assert.equal(status(() => api.fitLineWeighted(x, y, [0.1, 0, 0.1])), 'invalid_uncertainty');
  assert.equal(status(() => api.fitLineWeighted(x, y.slice(0, 2), sy)), 'dimension_mismatch');
  assert.equal(status(() => api.fitPolynomial(x, y, sy, 2, { scaleByReducedChi2: true })), 'no_degrees_of_freedom');
  assert.equal(status(() => api.fitLineYork(x, y, sy, sy, { rho: [0, 1, 0] })), 'invalid_uncertainty');
  assert.equal(status(() => api.fitGls([[1, 0], [1, 1], [1, 2]], y, [[1, 2, 0], [2, 1, 0], [0, 0, 1]])), 'not_positive_definite');
  const r = api.fitLineWeighted(x, y, sy);
  const { value, stdDev } = api.linePredict(r.params, r.cov, 1);
  assert.ok(Math.abs(value - (r.params[0] + r.params[1])) < 1e-12 && stdDev > 0);
  const values = api.fitParameters(r.params, r.cov);
  assert.ok(Math.abs(values[1].stdDev() - Math.sqrt(r.cov[1][1])) < 1e-12);
  values.forEach((v) => v.free());
});
