// Line fits with intrinsic scatter and the Bayesian line fit through the wasm module: replay of
// tests/fixtures/line_scatter.json and line_bayes.json (read in place) with the tolerances of the
// Rust tests, and invalid inputs.
// Run: node --test wasm/tests/line_scatter.mjs (the module is built by the gate first).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { FitError, load } from '../js/uncertain.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasmPath = process.env.WASM ?? `${root}target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm`;
const scatter = JSON.parse(readFileSync(`${root}tests/fixtures/line_scatter.json`, 'utf8'));
const bayes = JSON.parse(readFileSync(`${root}tests/fixtures/line_bayes.json`, 'utf8'));
const nums = (list) => list.map(Number);
// Largest difference scaled by the largest absolute entry of want, as in the Rust tests.
const rel = (got, want) => {
  const scale = Math.max(...want.map(Math.abs));
  return Math.max(...want.map((w, i) => Math.abs(got[i] - w) / scale));
};
const lines = { YOnX: 'y_on_x', XOnY: 'x_on_y', Bisector: 'bisector', Orthogonal: 'orthogonal' };

test('every case of the reference file is within its tolerance', async () => {
  const api = await load(readFileSync(wasmPath));
  const tol = scatter.header.tolerance_rel;
  assert.equal(scatter.cases.length, 3);
  for (const c of scatter.cases) {
    const { x, y, sx, sy } = c, rho = c.rho ?? undefined;
    for (const [name, line] of Object.entries(lines)) {
      const want = c.bces[name], r = api.fitLineBces(x, y, sx, sy, { rho, line });
      assert.ok(rel(r.params, nums(want.params)) <= tol, `${name} params`);
      assert.ok(rel(r.cov.flat(), nums(want.cov)) <= tol, `${name} cov`);
      assert.ok(rel([r.intrinsicVariance], [Number(want.intrinsic_variance)]) <= tol, `${name} variance`);
    }
    const e = c.eval;
    assert.ok(rel([api.lineChi2(x, y, sx, sy, [e.a, e.b], e.eps, { rho })], [Number(e.chi2)]) <= 1e-12, 'chi2');
    assert.ok(rel([api.lineLnLikelihood(x, y, sx, sy, [e.a, e.b], e.eps, { rho })], [Number(e.ln_likelihood)]) <= 1e-12, 'likelihood');
    const m = api.fitLineScatterMl(x, y, sx, sy, { rho });
    assert.ok(rel(m.params, [Number(c.ml.a), Number(c.ml.b)]) <= tol, 'ml params');
    assert.ok(rel([m.intrinsicVariance, m.lnLikelihood], [Number(c.ml.s), Number(c.ml.ln_likelihood)]) <= tol, 'ml scatter');
    const f = api.fitLineScatter(x, y, sx, sy, { rho });
    assert.equal(f.dof, x.length - 2);
    assert.ok(f.intrinsicSd === 0 || Math.abs(f.chi2 - f.dof) < 1e-6);
    const t = api.fitLineScatter(x, y, sx, sy, { rho, targetChi2: f.dof });
    assert.equal(t.intrinsicSd, f.intrinsicSd);
  }
});

test('the first 50 sweeps of the Bayesian fit agree with the reference chain', async () => {
  const api = await load(readFileSync(wasmPath));
  const c = bayes.chain;
  const r = api.fitLineBayes(c.x, c.y, c.sx, c.sy, {
    rho: c.rho, upperLimit: c.upper, components: c.components, burnIn: 0, samples: 50, seed: BigInt(c.seed), chain: true,
  });
  assert.equal(r.samples, 50);
  c.chain.forEach((row, i) => row.forEach((w, j) => {
    assert.ok(Math.abs(r.chain[i][j] - w) <= bayes.tolerance_chain_rel * Math.max(Math.abs(w), 1), `sweep ${i} item ${j}`);
  }));
});

test('invalid input throws FitError', async () => {
  const api = await load(readFileSync(wasmPath));
  const x = [0, 1, 2, 3, 4], y = [0, 1.5, 1.5, 3.5, 3], sx = [0, 0, 0, 0, 0], sy = [0.1, 0.1, 0.1, 0.1, 0.1];
  const status = (f) => { try { f(); } catch (e) { assert.ok(e instanceof FitError); return e.statusName; } return 'none'; };
  assert.equal(status(() => api.fitLineBces(x, y.slice(0, 4), sx, sy)), 'dimension_mismatch');
  assert.equal(status(() => api.fitLineBces(x, y, sx, sy, { line: 'nope' })), 'invalid_uncertainty');
  assert.equal(status(() => api.lineChi2(x, y, sx, [0, 1, 1, 1, 1], [0, 1], 0)), 'invalid_uncertainty');
  assert.equal(status(() => api.lineChi2(x, y, sx, sy, [0, 1], -1)), 'invalid_uncertainty');
  assert.equal(status(() => api.lineLnLikelihood(x, y, sx, sy, [Number.NaN, 1], 0)), 'non_finite');
  assert.equal(status(() => api.fitLineScatter(x, y, sx, sy, { targetChi2: 0 })), 'invalid_uncertainty');
  assert.equal(status(() => api.fitLineScatterMl(x.slice(0, 3), y.slice(0, 3), sx.slice(0, 3), sy.slice(0, 3))), 'too_few_points');
  assert.equal(status(() => api.fitLineBayes(x, y, sx, sy, { thin: 0 })), 'no_degrees_of_freedom');
});
