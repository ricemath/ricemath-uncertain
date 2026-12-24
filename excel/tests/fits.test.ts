import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/uncertain.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import {
  fitGls,
  fitLineWeighted,
  fitLineYork,
  fitLinearModel,
  fitPolynomial,
} from "../src/fits.ts";

// Replay of tests/fixtures/fit.json (read in place) with the tolerance of the fixture header.
const path = process.env.RICEMATH_UNCERTAIN_WASM;
assert.ok(path, "RICEMATH_UNCERTAIN_WASM must name the compiled module");
setEngine(await load(readFileSync(path)));
setErrorFactory((code, message) => new Error(`${code}: ${message}`));
const fixture = JSON.parse(
  readFileSync(fileURLToPath(new URL("../../tests/fixtures/fit.json", import.meta.url)), "utf8"),
) as { header: { tolerance_rel: number }; cases: Record<string, unknown>[] };
const nums = (list: unknown): number[] => (list as unknown[]).map(Number);
const column = (list: unknown): number[][] => nums(list).map((v) => [v]);
const rows = (flat: number[], width: number): number[][] =>
  Array.from({ length: flat.length / width }, (_, i) => flat.slice(i * width, (i + 1) * width));
const rel = (got: number[], want: number[]): number => {
  const scale = Math.max(...want.map(Math.abs));
  return Math.max(...want.map((w, i) => Math.abs((got[i] ?? Number.NaN) - w) / scale));
};

await test("Given each reference case, when the Excel fit runs, then it is within the tolerance", (): void => {
  const tol = fixture.header.tolerance_rel;
  assert.equal(fixture.cases.length, 7);
  for (const c of fixture.cases) {
    const wantP = nums(c["params"]);
    const p = wantP.length;
    const x = column(c["x"]);
    const y = column(c["y"]);
    let t: number[][];
    switch (c["kind"]) {
      case "weighted_line":
        t = fitLineWeighted(x, y, column(c["sy"]));
        break;
      case "york":
        t = fitLineYork(x, y, column(c["sx"]), column(c["sy"]), column(c["rho"]));
        break;
      case "polynomial":
        t = fitPolynomial(x, y, column(c["sy"]), Number(c["degree"]));
        break;
      case "linear_model":
        t = fitLinearModel(rows(nums(c["design"]), p), y, column(c["sy"]));
        break;
      case "gls":
        t = fitGls(rows(nums(c["design"]), p), y, rows(nums(c["covy"]), y.length));
        break;
      default:
        assert.fail(`kind ${String(c["kind"])}`);
    }
    const name = String(c["name"]);
    const stats = t[p + 1] ?? [];
    assert.equal(stats[1], c["dof"], name);
    assert.ok(rel((t[0] ?? []).slice(0, p), wantP) <= tol, `${name} params`);
    const cov = t.slice(1, p + 1).flatMap((row) => row.slice(0, p));
    assert.ok(rel(cov, nums(c["cov"])) <= tol, `${name} cov`);
    assert.ok(rel([stats[0] ?? Number.NaN], [Number(c["chi2"])]) <= tol, `${name} chi2`);
  }
});

await test("Given an uncertainty of 0, when the Excel fit runs, then it is #NUM!", (): void => {
  const x = [[0], [1], [2]];
  assert.throws(
    (): unknown => fitLineWeighted(x, [[1], [3], [5]], [[0.1], [0], [0.1]]),
    /#NUM!: Input\/value: invalid_uncertainty/,
  );
});
