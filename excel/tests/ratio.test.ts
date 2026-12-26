import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/uncertain.js";
import { setEngine } from "../src/engine.ts";
import * as ratio from "../src/ratio.ts";

// Replay of tests/fixtures/ratio.json (read in place) through the Excel functions.
const path = process.env.RICEMATH_UNCERTAIN_WASM;
assert.ok(path, "RICEMATH_UNCERTAIN_WASM must name the compiled module");
const api = await load(readFileSync(path));
setEngine(api);

interface Case {
  name: string;
  a: string;
  u_a: string;
  b: string;
  u_b: string;
  correlation: string;
  k: string;
  kind: string;
  lower?: string;
  upper?: string;
  at_most?: string;
  at_least?: string;
  x?: string;
}
const fixture = JSON.parse(
  readFileSync(new URL("../../tests/fixtures/ratio.json", import.meta.url), "utf8"),
) as {
  header: { tolerance_rel_f64: number };
  cases: Case[];
};
// Column of the result row for each limit: kind, lower, upper, at most, at least.
const columns: Readonly<Record<string, readonly number[]>> = {
  Bounded: [1, 2],
  Outside: [3, 4],
  AtMost: [3],
  AtLeast: [4],
  Unlimited: [],
};

function wanted(c: Case): number[] {
  const pick =
    c.kind === "Bounded"
      ? [c.lower, c.upper]
      : c.kind === "Outside"
        ? [c.at_most, c.at_least]
        : c.kind === "Unlimited"
          ? []
          : [c.x];
  return pick.map(Number);
}

await test("Given each oracle row, when replayed in Excel, then the kind is equal and the limits agree", (): void => {
  const tol = fixture.header.tolerance_rel_f64;
  for (const c of fixture.cases) {
    const out = ratio.ratioInterval(
      Number(c.a),
      Number(c.u_a),
      Number(c.b),
      Number(c.u_b),
      Number(c.correlation),
      Number(c.k),
    );
    const row = out[0] ?? [];
    assert.equal(row[0], c.kind, c.name);
    const used = columns[c.kind] ?? [];
    const want = wanted(c);
    const scale = Math.max(0, ...want.map(Math.abs));
    used.forEach((column, i) => {
      assert.ok(Math.abs(Number(row[column]) - (want[i] ?? Number.NaN)) <= tol * scale, c.name);
    });
    // A limit that does not exist is empty text, not a number.
    [1, 2, 3, 4]
      .filter((column) => !used.includes(column))
      .forEach((column) => {
        assert.equal(row[column], "", `${c.name} column ${String(column)}`);
      });
  }
});

await test("Given Outside and Unlimited, when read in Excel, then the kind shows and no bounded range", (): void => {
  assert.deepEqual(ratio.ratioInterval(1, 1, 1, 1, 0, 1.96), [["Unlimited", "", "", "", ""]]);
  const outside = ratio.ratioInterval(10, 0.5, 4, 2.4, 0, 1.96)[0] ?? [];
  assert.equal(outside[0], "Outside");
  assert.equal(outside[1], "");
  assert.equal(outside[2], "");
});

await test("Given two uncertain values, when RATIO_INTERVAL_OF runs, then shared inputs are used", (): void => {
  const x = api.create(10, 0.5);
  const same = ratio.ratioIntervalOf(x, x, 1.96)[0] ?? [];
  assert.equal(same[0], "Bounded");
  assert.ok(Math.abs(Number(same[1]) - 1) < 1e-12 && Math.abs(Number(same[2]) - 1) < 1e-12);
  const plain = ratio.ratioInterval(10, 0.5, 4, 0.8, 0, 1.96)[0] ?? [];
  const of = ratio.ratioIntervalOf(api.create(10, 0.5), api.create(4, 0.8), 1.96)[0] ?? [];
  assert.deepEqual(of.slice(0, 1), plain.slice(0, 1));
  assert.ok(Math.abs(Number(of[1]) - Number(plain[1])) < 1e-12);
});

await test("Given an invalid input, when RATIO_INTERVAL runs, then it gives #NUM!", (): void => {
  assert.throws((): unknown => ratio.ratioInterval(1, 1, 0, 0, 0, 2), /#NUM!.*zero_denominator/);
  assert.throws((): unknown => ratio.ratioInterval(1, 1, 1, 1, 0, 0), /#NUM!/);
});
