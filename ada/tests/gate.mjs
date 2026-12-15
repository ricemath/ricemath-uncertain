import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import test from "node:test";

const gate = readFileSync("tools/gate.sh", "utf8");
const start = gate.indexOf("# Ada tools are optional.");
const end = gate.indexOf('step "Python: ruff check', start);
const steps = gate.slice(start, end)
  .replace(/step "Ada: missing-tool[^\n]*\nnode --test ada\/tests\/gate.mjs\n/, "");

test("Given no gprbuild, when Ada steps run, then all skip and finish green", () => {
  assert.ok(start > 0 && end > start);
  const result = spawnSync("bash", ["-c", `
set -euo pipefail
optional_tool() { return 1; }
step() { :; }
${steps}
printf 'GATE GREEN\\n'
`], { encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.trim().split("\n"), [
    "SKIPPED: gprbuild",
    "SKIPPED: gnatformat",
    "SKIPPED: gnatcheck",
    "SKIPPED: gnatprove",
    "SKIPPED: AUnit",
    "GATE GREEN",
  ]);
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
