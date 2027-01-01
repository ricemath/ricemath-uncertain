import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { load, STATUS, UncertainError } from "../../wasm/js/uncertain.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { covariance, correlation } from "../src/functions.ts";

await test("Given no engine, when read, then initialization fails", (): void => {
  assert.throws((): unknown => engine(), /not initialized/);
});
const path = process.env.RICEMATH_UNCERTAIN_WASM;
assert.ok(path, "RICEMATH_UNCERTAIN_WASM must name the compiled module");
const api = await load(readFileSync(path));
setEngine(api);

await test("Given wasm values, dispatch equals the wrapper and analytic results", (): void => {
  const a = api.create(10, 0.5);
  const b = a.neg();
  const c = api.create(20, 2);
  const exact = api.exact(1);
  try {
    for (const [left, right] of [
      [a, b],
      [a, c],
      [a, a],
      [a, exact],
    ] as const) {
      assert.ok(Object.is(covariance(left, right), api.covariance(left, right)));
      assert.ok(Object.is(correlation(left, right), api.correlation(left, right)));
    }
    assert.equal(covariance(a, b), -a.variance());
    assert.equal(correlation(a, b), -1);
    assert.equal(covariance(a, c), 0);
    assert.equal(correlation(a, c), 0);
    assert.ok(Number.isNaN(correlation(a, exact)));
  } finally {
    for (const value of [a, b, c, exact]) value.free();
  }
});

await test("Given invalid std_dev, call throws NUM naming the input", (): void => {
  assert.throws((): unknown => call(() => api.create(1, -1)), /#NUM!.*std_dev/);
});

await test("Given wrapper status errors, call maps input and internal failures", (): void => {
  for (const status of [1, 2, 3, 4, 5, 8, 10]) {
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new UncertainError(status, api.statusName(status));
        }),
      /#NUM!/,
    );
  }
  assert.throws(
    (): unknown =>
      call((): never => {
        throw new UncertainError(STATUS.UNKNOWN_ERROR, "unknown_error");
      }),
    /#VALUE!/,
  );
  const original = new TypeError("original");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  assert.equal(
    call((): number => 42),
    42,
  );
});

await test("Given an Office error factory, call throws its result", (): void => {
  const mapped = new Error("Office error");
  setErrorFactory((code, message): Error => {
    assert.equal(code, "#NUM!");
    assert.match(message, /std_dev/);
    return mapped;
  });
  try {
    assert.throws(
      (): unknown => call(() => api.create(1, NaN)),
      (error: unknown): boolean => error === mapped,
    );
  } finally {
    setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  }
});

const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
// The Excel steps run from `  JS_TOOLS=` up to, not including, `  XLL_CC=` (the first step after them).
function excelSteps(source: string): string {
  const start = source.indexOf("  JS_TOOLS=");
  const end = source.indexOf("\n  XLL_CC=", start);
  assert.ok(start >= 0, "gate.sh has no JS_TOOLS= start mark");
  assert.ok(end > start, "gate.sh has no XLL_CC= end mark after the start mark");
  return source.slice(start, end + 1);
}
const tail = excelSteps(gate);
const helpersStart = gate.indexOf("\nfail()");
const helpersEnd = gate.indexOf("\nrequire_target()", helpersStart);
assert.ok(helpersStart >= 0 && helpersEnd > helpersStart, "gate.sh has no tool-check functions");
const setup = `set -euo pipefail; step() { printf "\\n== %s\\n" "$*"; }; ${gate.slice(helpersStart, helpersEnd)}\n`;

await test("Given missing optional tools, the Excel steps fail and name the missing tool", (): void => {
  const result = spawnSync("bash", ["-c", `${setup} command() { return 1; }; ${tail}`], {
    encoding: "utf8",
    env: { ...process.env, RICEMATH_JS_TOOLS: "/nonexistent-excel-tools" },
    timeout: 10_000,
  });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /MISSING TOOL: node/);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED/);
  const later = [
    "XLL",
    "Kotlin package tests",
    "PHP package tests",
    "Swift package tests",
    "Visual Basic package tests",
  ];
  for (const step of later) {
    assert.ok(!tail.includes(step), `the Excel text must not run the step: ${step}`);
  }
});

await test("Given a slow step after the Excel steps, the Excel text still finishes at once", (): void => {
  // The sleep goes into the XLL step, the first step after the Excel steps.
  const slow = gate.replace(/\n  XLL_CC=[^\n]*/, (line: string): string => `${line}\n  sleep 60`);
  assert.notEqual(slow, gate);
  assert.equal(excelSteps(slow), tail);
  const result = spawnSync("bash", ["-c", `${setup} command() { return 1; }; ${tail}`], {
    encoding: "utf8",
    env: { ...process.env, RICEMATH_JS_TOOLS: "/nonexistent-excel-tools" },
    timeout: 10_000,
  });
  assert.equal(result.status, 1, result.stderr);
});

await test("Given the gate script, GATE GREEN is printed once and after every step", (): void => {
  const marks = gate.split("GATE GREEN").length - 1;
  assert.equal(marks, 1);
  const lastStep = gate.lastIndexOf('step "');
  assert.ok(gate.indexOf("GATE GREEN") > lastStep, "GATE GREEN must follow the last step");
});

await test("Given malformed suppressions, the gate reports file and line", (): void => {
  const disable = "eslint" + "-disable";
  const directory = mkdtempSync(join(tmpdir(), "uncertain-excel-"));
  const lint = tail.slice(tail.indexOf("  python3 -I"), tail.indexOf('  step "Excel: manifest'));
  try {
    mkdirSync(join(directory, "excel"));
    for (const comment of [
      `// ${disable}`,
      `// ${disable}-next-line rule`,
      `// ${disable}-next-line -- reason`,
    ]) {
      writeFileSync(join(directory, "excel", "bad.ts"), `${comment}\n`);
      const result = spawnSync("bash", ["-c", `set -e; ${lint}`], {
        cwd: directory,
        encoding: "utf8",
        timeout: 10_000,
      });
      assert.notEqual(result.status, 0);
      assert.match(result.stderr, /excel\/bad.ts:1:/);
    }
    writeFileSync(
      join(directory, "excel", "bad.ts"),
      `// ${disable}-next-line rule -- explanation\n`,
    );
    const result = spawnSync("bash", ["-c", `set -e; ${lint}`], {
      cwd: directory,
      encoding: "utf8",
      timeout: 10_000,
    });
    assert.equal(result.status, 0, result.stderr);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});
