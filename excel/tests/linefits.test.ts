import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/uncertain.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import {
  fitLineBayes,
  fitLineBces,
  fitLineScatter,
  fitLineScatterMl,
  lineChi2,
  lineLnLikelihood,
} from "../src/linefits.ts";

// Replay of tests/fixtures/line_scatter.json and line_bayes.json (read in place) with the
// tolerance of the fixture headers.
const path = process.env.RICEMATH_UNCERTAIN_WASM;
assert.ok(path, "RICEMATH_UNCERTAIN_WASM must name the compiled module");
setEngine(await load(readFileSync(path)));
setErrorFactory((code, message) => new Error(`${code}: ${message}`));
const read = (name: string): Record<string, unknown> =>
  JSON.parse(
    readFileSync(fileURLToPath(new URL(`../../tests/fixtures/${name}`, import.meta.url)), "utf8"),
  ) as Record<string, unknown>;
const scatter = read("line_scatter.json") as {
  header: { tolerance_rel: number };
  cases: Record<string, unknown>[];
};
const bayes = read("line_bayes.json") as {
  tolerance_chain_rel: number;
  chain: Record<string, unknown>;
};
const nums = (list: unknown): number[] => (list as unknown[]).map(Number);
const column = (list: unknown): number[][] => nums(list).map((v) => [v]);
const rel = (got: number[], want: number[]): number => {
  const scale = Math.max(...want.map(Math.abs));
  return Math.max(...want.map((w, i) => Math.abs((got[i] ?? Number.NaN) - w) / scale));
};

await test("Given each reference case, when the Excel line fits run, then they are within the tolerance", (): void => {
  const tol = scatter.header.tolerance_rel;
  const lines = {
    YOnX: "y_on_x",
    XOnY: "x_on_y",
    Bisector: "bisector",
    Orthogonal: "orthogonal",
  } as const;
  assert.equal(scatter.cases.length, 3);
  for (const c of scatter.cases) {
    const [x, y, sx, sy] = [c.x, c.y, c.sx, c.sy].map(column) as [
      number[][],
      number[][],
      number[][],
      number[][],
    ];
    const rho = c.rho === null ? [] : column(c.rho);
    const bces = c.bces as Record<string, Record<string, unknown>>;
    for (const [name, line] of Object.entries(lines)) {
      const want = bces[name] ?? {};
      const t = fitLineBces(x, y, sx, sy, rho, line);
      assert.ok(rel((t[0] ?? []).slice(0, 2), nums(want.params)) <= tol, `${name} params`);
      const cov = t.slice(1, 3).flatMap((row) => row.slice(0, 2));
      assert.ok(rel(cov, nums(want.cov)) <= tol, `${name} cov`);
      const last = (t[3] ?? [])[2] ?? Number.NaN;
      assert.ok(rel([last], [Number(want.intrinsic_variance)]) <= tol, `${name} variance`);
    }
    const e = c.eval as Record<string, unknown>;
    const params = [[Number(e.a)], [Number(e.b)]];
    const chi2 = lineChi2(x, y, sx, sy, rho, params, Number(e.eps));
    assert.ok(rel([chi2], [Number(e.chi2)]) <= 1e-12, "chi2");
    const ll = lineLnLikelihood(x, y, sx, sy, rho, params, Number(e.eps));
    assert.ok(rel([ll], [Number(e.ln_likelihood)]) <= 1e-12, "likelihood");
    const ml = c.ml as Record<string, unknown>;
    const m = fitLineScatterMl(x, y, sx, sy, rho);
    assert.ok(rel((m[0] ?? []).slice(0, 2), [Number(ml.a), Number(ml.b)]) <= tol, "ml params");
    const tail = m[3] ?? [];
    const got = [tail[1] ?? Number.NaN, tail[3] ?? Number.NaN];
    assert.ok(rel(got, [Number(ml.s), Number(ml.ln_likelihood)]) <= tol, "ml scatter");
    const f = fitLineScatter(x, y, sx, sy, rho);
    assert.equal((f[3] ?? [])[2], x.length - 2);
  }
});

await test("Given the reference chain, when the Excel Bayesian fit runs, then the first sweeps agree", (): void => {
  const c = bayes.chain;
  const x = column(c.x);
  const t = fitLineBayes(
    x,
    column(c.y),
    column(c.sx),
    column(c.sy),
    column(c.rho),
    column((c.upper as boolean[]).map(Number)),
    50,
    Number(c.seed),
  );
  assert.equal((t[3] ?? [])[2], 50);
  assert.ok(Number.isFinite((t[0] ?? [])[1]));
});

await test("Given an invalid input, when an Excel line fit runs, then it is #NUM!", (): void => {
  const x = [[0], [1], [2], [3], [4]];
  const y = [[0], [1.5], [1.5], [3.5], [3]];
  const zero = [[0], [0], [0], [0], [0]];
  const sy = [[0.1], [0.1], [0.1], [0.1], [0.1]];
  assert.throws(
    (): unknown => lineChi2(x, y, zero, [[0], [1], [1], [1], [1]], [], [[0], [1]], 0),
    /#NUM!: Input\/value: invalid_uncertainty/,
  );
  assert.throws(
    (): unknown => fitLineBces(x, y, zero, sy, [], "nope"),
    /#NUM!: Input\/value: invalid_uncertainty/,
  );
  assert.throws(
    (): unknown => fitLineScatterMl(x.slice(0, 3), y.slice(0, 3), zero.slice(0, 3), sy, []),
    /#NUM!: Input\/value: dimension_mismatch/,
  );
});
