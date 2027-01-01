// CLI and gate regressions; each subprocess runs a bounded number of cases.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync, mkdirSync, mkdtempSync } from "node:fs";
import { resolve, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(fileURLToPath(new URL("..", import.meta.url)));
const scratch = mkdtempSync(join(root, "target/random-check/cli-"));
const tool = join(root, "tools/random_check.py");
const env = { ...process.env };
delete env.RICEMATH_RANDOM_SEED;

function check(args, seed) {
  const runEnv = { ...env };
  if (seed !== undefined) runEnv.RICEMATH_RANDOM_SEED = String(seed);
  return spawnSync("python3", ["-I", tool, ...args], {
    cwd: root, env: runEnv, encoding: "utf8", timeout: 15000,
  });
}

const self = check(["--self-test"]);
assert.equal(self.status, 0, self.stdout + self.stderr);
assert.match(self.stdout, /random check self-test: ok/);
console.log("random_inputs: wrong_result_and_retry passed");

const tableA = join(scratch, "a.tsv");
const tableB = join(scratch, "b.tsv");
const argsA = ["--count", "2", "--table", tableA];
const argsB = ["--count", "2", "--table", tableB];
const fixedA = check(argsA, 571);
const fixedB = check(argsB, 571);
assert.equal(fixedA.status, 0, fixedA.stdout + fixedA.stderr);
assert.equal(fixedB.status, 0, fixedB.stdout + fixedB.stderr);
assert.equal(fixedA.stdout, fixedB.stdout);
assert.equal(readFileSync(tableA, "utf8"), readFileSync(tableB, "utf8"));
assert.match(fixedA.stdout, /^random check: seed 571\n/);
console.log("random_inputs: fixed_seed_replay passed");

const freshA = check(argsA);
const freshB = check(argsB);
assert.equal(freshA.status, 0, freshA.stdout + freshA.stderr);
assert.equal(freshB.status, 0, freshB.stdout + freshB.stderr);
assert.match(freshA.stdout, /^random check: seed \d+\n/);
assert.match(freshB.stdout, /^random check: seed \d+\n/);
assert.notEqual(freshA.stdout.split("\n")[0], freshB.stdout.split("\n")[0]);
const rowsA = readFileSync(tableA, "utf8").split("\n").slice(1);
const rowsB = readFileSync(tableB, "utf8").split("\n").slice(1);
assert.notDeepEqual(rowsA, rowsB);
for (const row of rowsA.filter(Boolean)) {
  const [name, ...cells] = row.split("\t");
  assert.ok(name && !name.startsWith("rm_uncertain_"));
  for (const value of cells) {
    assert.match(value, /^(d:[0-9a-f]{16}|f:[0-9a-f]{8}|i:-?\d+|r:-?\d+\/\d+|u:d:[0-9a-f]{16},d:[0-9a-f]{16})$/);
  }
}
console.log("random_inputs: fresh_seed_and_typed_table passed");

const absent = check(["--library", join(scratch, "missing.so")], 571);
assert.equal(absent.status, 1);
assert.match(absent.stdout, /^random check: seed 571\n/);
assert.match(absent.stdout, /repeat with RICEMATH_RANDOM_SEED=571/);
assert.equal(check(["--count", "0"], 571).status, 1);
console.log("random_inputs: missing_library_and_zero_count passed");

// The tool audits exact agreement between header classification and exclusions.
assert.ok(readFileSync(join(root, "tools/random_inputs.d/not-drawn.tsv"), "utf8").includes("format_f32\t"));
assert.match(fixedA.stdout, /100 cases, 50 functions, 0 failures/);
console.log("random_inputs: header_exclusion_inventory passed");

const part = readFileSync(join(root, "tools/gate.d/40-random-inputs.sh"), "utf8");
function gate(cwd, extraEnv = {}) {
  return spawnSync("/bin/bash", ["-c", 'set -euo pipefail; step() { :; }; fail() { printf "%s\\n" "$*"; exit 1; }; ' + part], {
    cwd, env: { ...env, ...extraEnv }, encoding: "utf8", timeout: 15000,
  });
}
const noPython = gate(root, { PATH: scratch });
assert.equal(noPython.status, 1);
assert.match(noPython.stdout, /missing required tool: python3/);
const noLibrary = gate(root, { RICEMATH_UNCERTAIN_LIB: join(scratch, "absent.so") });
assert.equal(noLibrary.status, 1);
assert.match(noLibrary.stdout, /missing C library/);
const noTool = gate(scratch);
assert.equal(noTool.status, 1);
assert.match(noTool.stdout, /missing tools\/random_check.py/);

const fake = join(scratch, "fake");
mkdirSync(fake);
writeFileSync(join(fake, "python3"), '#!/bin/bash\nif [[ "$*" == *--table* ]]; then printf "# seed 1\\n" > "$WORK/random.tsv"; fi\n', { mode: 0o755 });
const emptyTable = gate(root, { PATH: fake + ":" + env.PATH, WORK: scratch });
assert.equal(emptyTable.status, 1, emptyTable.stdout + emptyTable.stderr);
assert.match(emptyTable.stdout, /random table has no case/);
console.log("random_inputs: gate_missing_prerequisites_and_empty_table passed");
