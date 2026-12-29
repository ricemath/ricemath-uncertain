import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import test from "node:test";
import { readFixture, within } from "./scalar_replay.mjs";

const gate = readFileSync("tools/gate.sh", "utf8");
const start = gate.indexOf("# Ada build files stay outside ada/.");
const end = gate.indexOf('step "Python: ruff check', start);
const steps = gate.slice(start, end)
  .replace(/step "Ada: missing-tool[^\n]*\nnode --test ada\/tests\/gate.mjs\n/, "");

test("Given no gprbuild, when Ada steps run, then the gate fails with the tool name", () => {
  assert.ok(start > 0 && end > start);
  const result = spawnSync("/bin/bash", ["-c", `
set -euo pipefail
optional_tool() { return 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || { printf 'gate: ERROR: required tool %s is not installed\n' "$1" >&2; exit 1; }; }
step() { :; }
git() { :; }
${steps}
printf 'GATE GREEN\n'
`], { encoding: "utf8", env: { ...process.env, PATH: "/uncertain-no-tools" } });
  assert.notEqual(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stderr, /required tool gprbuild is not installed/);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED: gprbuild|SKIPPED: AUnit|GATE GREEN/);
});

test("Given Rust error text, when Ada cases are read, then each is covered", () => {
  const rust = readFileSync("src/uncertain.rs", "utf8");
  const tests = readFileSync("ada/tests/api_tests.adb", "utf8");
  const messages = [...rust.matchAll(/Self::\w+ => "([^"]+)"/g)];
  assert.equal(messages.length, 6);
  for (const [, message] of messages) assert.ok(tests.includes(`"${message}"`));
  const chunk = readFileSync("src/batch.rs", "utf8")
    .match(/pub const BATCH_CHUNK: usize = (\d+);/)[1];
  assert.ok(tests.includes(`Check_Count (Float_Types.Batch_Chunk, ${chunk})`));
  assert.ok(tests.includes(`Check_Count (Long_Float_Types.Batch_Chunk, ${chunk})`));
});

// The probe streams scalars so no generated fixture or settings file is needed.
test("Given both oracle routes and Go points, when Ada helpers run, then tolerances hold", async (t) => {
  if (spawnSync("gprbuild", ["--version"]).status !== 0 ||
      spawnSync("gprls", ["-P", "aunit", "-s"]).status !== 0) {
    throw new Error("required tool gprbuild or AUnit is not installed");
  }
  const { replayScalars } = await import("./scalar_replay.mjs");
  assert.ok(replayScalars() > 1000);
});

// These are the row counts used by the Go fixture replay.
test("Given each fixture, when read, then its row count matches Go", () => {
  for (const [name, count] of Object.entries({
    "arith_o.jsonl": 2048, "arith_x.jsonl": 2048,
    "math_o.jsonl": 2494, "math_x.jsonl": 2494, "propagation.json": 12,
  })) assert.equal(readFixture(name).rows.length, count, name);
});

test("Given a malformed row, when read, then the error names its line", () => {
  assert.throws(() => readFixture("bad.jsonl", '{}\n\n{"d":[1,2}'), /line 3:/);
  assert.throws(() => readFixture("empty.jsonl", ""), /line 1: header missing/);
});

test("Given replay values, when compared, then zero and nonfinite rules hold", () => {
  const { tolerance_rel: tol, tolerance_rel_by_function: overrides } = readFixture("math_x.jsonl").header;
  assert.ok(overrides.tanh > tol);
  assert.ok(within(0, 0, tol));
  assert.ok(within(tol, 0, tol));
  assert.ok(!within(2 * tol, 0, tol));
  assert.ok(within(NaN, NaN, tol));
  assert.ok(within(Infinity, Infinity, tol));
  assert.ok(within(-Infinity, -Infinity, tol));
  assert.ok(!within(Infinity, -Infinity, tol));
  assert.ok(!within(NaN, 0, tol));
  assert.ok(!within(Infinity, 1, tol));
});
await import("./math_replay.mjs");

await import("./value_replay.mjs");

await import("./scatter_replay.mjs");
