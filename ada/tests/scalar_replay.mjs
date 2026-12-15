import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const source = JSON.parse(readFileSync("tools/oracle/cases_math.json", "utf8"));
const number = (value) => ({ nan: NaN, inf: Infinity, "+inf": Infinity, "-inf": -Infinity }[String(value).toLowerCase()] ?? Number(value));
const text = (value) => Number.isNaN(value) ? "NaN" : value === Infinity ? "Inf" : value === -Infinity ? "-Inf" : Object.is(value, -0) ? "-0.0" : String(value);

// JSONL has a metadata line followed by rows. JSON stores its rows in cases.
// JSONL errors identify the physical line; no fixture data is generated here.
export function readFixture(name, text = readFileSync(`tests/fixtures/${name}`, "utf8")) {
  const parse = (line, index) => {
    try {
      const value = JSON.parse(line);
      assert.ok(value && typeof value === "object" && !Array.isArray(value));
      return value;
    } catch (error) {
      throw new Error(`${name}: line ${index + 1}: ${error.message}`);
    }
  };
  if (!name.endsWith(".jsonl")) {
    const value = parse(text, 0);
    return { header: value.header, rows: value.cases };
  }
  const values = text.split("\n").flatMap((line, index) => line.trim() ? [parse(line, index)] : []);
  assert.ok(values.length, `${name}: line 1: header missing`);
  const [header, ...rows] = values;
  return { header, rows };
}

export function within(actual, expected, tolerance) {
  return Number.isNaN(expected) ? Number.isNaN(actual) :
    !Number.isFinite(expected) ? actual === expected :
    Number.isFinite(actual) && Math.abs(actual - expected) / (expected === 0 ? 1 : Math.abs(expected)) <= tolerance;
}

export function replayScalars() {
  const build = spawnSync("nice", ["-n", "10", "gprbuild", "-P", "ada/tests/tests.gpr", "-j2"], { encoding: "utf8" });
  assert.equal(build.status, 0, build.stdout + build.stderr);
  const cases = [];
  for (const route of ["o", "x"]) {
    const { header, rows } = readFixture(`math_${route}.jsonl`);
    assert.equal(rows.length, source.cases.length);
    for (const row of rows) {
      const c = source.cases[row.id];
      if (c.composed || c.expression.args?.[0]?.input !== 0 || row.nominal === undefined) continue;
      const rhs = c.expression.args[1];
      const y = rhs ? rhs.constant ?? c.nominals[rhs.input] : 0;
      cases.push({ op: c.function, x: c.nominals[0], y, expected: number(row.nominal), tol: header.tolerance_rel_by_function?.[c.function] ?? header.tolerance_rel, context: `${route}:${row.id}` });
    }
  }
  const go = spawnSync("nice", ["-n", "10", "go", "run", "-p", "2", "ada/tests/scalar_reference.go"], { encoding: "utf8", env: { ...process.env, GOMAXPROCS: "2", GOPROXY: "off" } });
  assert.equal(go.status, 0, go.stderr);
  const tolerance = readFixture("math_o.jsonl").header.tolerance_rel;
  for (const line of go.stdout.trim().split("\n")) {
    const [op, x, y, expected] = line.split(" ");
    cases.push({ op, x: number(x), y: number(y), expected: number(expected), tol: tolerance, context: "Go test point" });
  }
  // Exact identities form a separate route for helpers outside the oracle cases.
  for (const [op, x, y, expected] of [
    ["floor", -0.5, 0, -1], ["round", -0.5, 0, -1],
    ["copysign", 2, -0, -2], ["abs", -0.5, 0, 0.5],
    ["fmax", NaN, 2, 2], ["fmax", 2, NaN, 2], ["fmax", NaN, NaN, NaN],
    ["sqrt", -1, 0, NaN], ["ln", -1, 0, NaN], ["ln", 0, 0, -Infinity],
    ["hypot", Infinity, NaN, Infinity], ["pow", -1, Infinity, 1],
  ]) cases.push({ op, x, y, expected, tol: tolerance, context: "identity" });
  const input = cases.flatMap(({op, x, y}) => [op, text(x), text(y)]).join("\n") + "\n";
  const run = spawnSync("target/ada/bin/scalar_probe", [], { input, encoding: "utf8", maxBuffer: 2 ** 22 });
  assert.equal(run.status, 0, run.stderr);
  const values = run.stdout.trim().split("\n").map(v => number(v.trim().toLowerCase()));
  assert.equal(values.length, cases.length);
  for (const [i, c] of cases.entries()) {
    const actual = values[i];
    assert.ok(within(actual, c.expected, c.tol),
      `${c.context} ${c.op}(${c.x},${c.y}): ${actual} != ${c.expected}, tolerance ${c.tol}`);
  }
  return cases.length;
}
