import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, type Uncertain } from "../../wasm/js/uncertain.js";
import * as combine from "../src/combine.ts";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

// Replay of the new Excel functions against the reference data, read in place.
const path = process.env.RICEMATH_UNCERTAIN_WASM;
assert.ok(path, "RICEMATH_UNCERTAIN_WASM must name the compiled module");
const api = await load(readFileSync(path));
setEngine(api);

type Unary = (value: Uncertain) => Uncertain;
type Binary = (a: Uncertain, b: Uncertain) => Uncertain;
type Scalar = (value: Uncertain, argument: number) => Uncertain;

/** C name without the prefix -> Excel wrapper. */
const unary: Readonly<Record<string, Unary>> = {
  abs: functions.abs,
  neg: functions.neg,
  sqrt: functions.sqrt,
  cbrt: functions.cbrt,
  exp2: functions.exp2,
  exp_m1: functions.expM1,
  ln_1p: functions.ln1p,
  log10: functions.log10,
  log2: functions.log2,
  cos: functions.cos,
  acos: functions.acos,
  asin: functions.asin,
  atan: functions.atan,
  sinh: functions.sinh,
  cosh: functions.cosh,
  tanh: functions.tanh,
  asinh: functions.asinh,
  acosh: functions.acosh,
  atanh: functions.atanh,
};
const binary: Readonly<Record<string, Binary>> = {
  sub: functions.subValues,
  div: functions.divValues,
  atan2: functions.atan2Values,
  hypot: functions.hypotValues,
};
const scalar: Readonly<Record<string, Scalar>> = { powf: functions.powf, powi: functions.powi };

interface Row {
  id: number;
  function: string;
  o_outcome: string;
  nominal?: string;
  std_dev?: string;
}
interface Case {
  nominals: number[];
  covariance: number[][];
  expression: { args?: { input?: number; constant?: number }[] };
  composed: boolean;
}

const root = new URL("../../", import.meta.url);
const lines = readFileSync(new URL("tests/fixtures/math_o.jsonl", root), "utf8")
  .split("\n")
  .filter((line) => line.trim() !== "");
const header = JSON.parse(lines[0] ?? "{}") as {
  tolerance_rel: number;
  tolerance_rel_by_function: Record<string, number>;
};
const rows = lines.slice(1).map((line) => JSON.parse(line) as Row);
const cases = (
  JSON.parse(readFileSync(new URL("tools/oracle/cases_math.json", root), "utf8")) as {
    cases: Case[];
  }
).cases;

function close(actual: number, expected: number, tolerance: number, label: string): void {
  const scale = expected === 0 ? 1 : Math.abs(expected);
  assert.ok(
    Math.abs(actual - expected) <= tolerance * scale,
    `${label}: ${String(actual)} vs ${String(expected)}`,
  );
}

function pick(item: Case, inputs: Uncertain[], arg: number): Uncertain {
  const found = inputs[item.expression.args?.[arg]?.input ?? -1];
  assert.ok(found !== undefined);
  return found;
}

function replay(name: string, run: (item: Case, inputs: Uncertain[]) => Uncertain | null): number {
  const tolerance = header.tolerance_rel_by_function[name] ?? header.tolerance_rel;
  let count = 0;
  for (const row of rows.filter((r) => r.function === name && r.o_outcome === "values")) {
    const item = cases[row.id];
    assert.ok(item !== undefined, `case ${String(row.id)}`);
    if (item.composed || item.expression.args?.[0]?.input !== 0) continue;
    const inputs = api.correlatedValues(item.nominals, item.covariance);
    const result = run(item, inputs);
    if (result === null) continue;
    close(result.nominal(), Number(row.nominal), tolerance, `${name} ${String(row.id)} nominal`);
    close(result.stdDev(), Number(row.std_dev), tolerance, `${name} ${String(row.id)} std_dev`);
    count += 1;
  }
  return count;
}

for (const [name, fn] of Object.entries(unary)) {
  await test(`Given the reference data, ${name} replays within the tolerance`, (): void => {
    if (name === "neg") return; // neg is in fresh_points.tsv, replayed below
    assert.ok(replay(name, (item, inputs) => fn(pick(item, inputs, 0))) > 0);
  });
}
for (const [name, fn] of Object.entries(binary)) {
  await test(`Given the reference data, ${name} replays within the tolerance`, (): void => {
    if (name === "sub" || name === "div") return; // replayed from fresh_points.tsv below
    const n = replay(name, (item, inputs) => fn(pick(item, inputs, 0), pick(item, inputs, 1)));
    assert.ok(n > 0);
  });
}
for (const [name, fn] of Object.entries(scalar)) {
  await test(`Given the reference data, ${name} replays within the tolerance`, (): void => {
    const n = replay(name, (item, inputs) =>
      fn(pick(item, inputs, 0), item.expression.args?.[1]?.constant ?? Number.NaN),
    );
    assert.ok(n > 0);
  });
}

await test("Given fresh_points.tsv, neg, sub and div replay within the tolerance", (): void => {
  const text = readFileSync(new URL("tests/sverif/generated/fresh_points.tsv", root), "utf8");
  const seen = new Set<string>();
  for (const line of text.split("\n")) {
    if (line === "" || line.startsWith("#")) continue;
    const [op, x, y, sigma, nominal, std] = line.split("\t") as [
      string,
      string,
      string,
      string,
      string,
      string,
    ];
    if (op !== "neg" && op !== "sub" && op !== "div") continue;
    const a = api.create(Number(x), Number(sigma));
    const b = api.create(y === "-" ? 0 : Number(y), Number(sigma));
    const r = op === "neg" ? functions.neg(a) : binary[op]?.(a, b);
    assert.ok(r !== undefined);
    close(r.nominal(), Number(nominal), header.tolerance_rel, `${op} nominal`);
    close(r.stdDev(), Number(std), header.tolerance_rel, `${op} std_dev`);
    seen.add(op);
  }
  assert.deepEqual([...seen].sort(), ["div", "neg", "sub"]);
});

await test("Given combine.json, the combine functions replay within the tolerance", (): void => {
  const fixture = JSON.parse(
    readFileSync(new URL("tests/fixtures/combine.json", root), "utf8"),
  ) as {
    header: { tolerance_rel: number };
    cases: {
      kind: string;
      x: string[];
      u?: string[];
      cov?: string[];
      mean: string;
      u_internal: string;
      weights?: string[];
      u_scaled?: string;
    }[];
  };
  const tol = fixture.header.tolerance_rel;
  for (const c of fixture.cases) {
    const x = [c.x.map(Number)];
    let out: number[][];
    if (c.kind === "plain") {
      const u = [(c.u ?? []).map(Number)];
      out = combine.weightedMean(x, u);
      close(
        combine.weightedMeanScaled(x, u)[0]?.[5] ?? Number.NaN,
        Number(c.u_scaled),
        tol,
        "scaled",
      );
      (combine.weightsOfMean(u)[0] ?? []).forEach((w, i) => {
        close(w, Number(c.weights?.[i]), tol, "weight");
      });
    } else {
      const n = c.x.length;
      const cov = (c.cov ?? []).map(Number);
      out = combine.weightedMeanCorrelated(
        x,
        Array.from({ length: n }, (_, i) => cov.slice(i * n, (i + 1) * n)),
      );
    }
    close(out[0]?.[0] ?? Number.NaN, Number(c.mean), tol, "mean");
    close(out[0]?.[1] ?? Number.NaN, Number(c.u_internal), tol, "u_internal");
  }
});

await test("Given two uncertain values, weighted_mean_of and agrees_within work", (): void => {
  const a = api.create(10, 1);
  const b = api.create(12, 2);
  const mean = combine.weightedMeanOf([a, b]);
  assert.ok(Math.abs(mean.nominal() - 10.4) < 1e-12);
  assert.equal(combine.agreesWithin(10, 1, 12, 1, 0, 2), true);
  assert.equal(combine.agreesWithin(10, 1, 12, 1, 0, 1), false);
});

await test("Given an invalid input, a new function gives an Excel number error", (): void => {
  assert.throws((): unknown => combine.weightedMean([], []), /#NUM!.*combine_empty/);
  assert.throws((): unknown => combine.weightedMean([[1]], [[1, 2]]), /#NUM!/);
  assert.throws((): unknown => combine.weightedMean([[1, 2]], [[1, 0]]), /#NUM!/);
  assert.throws((): unknown => combine.weightsOfMean([[1, -1]]), /#NUM!/);
  assert.throws((): unknown => combine.agreesWithin(Number.NaN, 1, 1, 1, 0, 1), /#NUM!/);
  assert.throws((): unknown => combine.weightedMeanOf([]), /#NUM!/);
  const a = api.create(1, 0.1);
  assert.throws((): unknown => functions.powi(a, 1.5), /#NUM!/);
});
