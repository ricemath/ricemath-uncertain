import assert from "node:assert/strict";
import { spawnSync, type SpawnSyncReturns } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdtempSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const repo = fileURLToPath(new URL("../..", import.meta.url));
const script = fileURLToPath(new URL("../tools/addin.mjs", import.meta.url));
const wasmCandidates = [
  "target/wasm/ricemath_uncertain_wasm.wasm",
  "target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm",
  "target/wasm32-unknown-unknown/debug/ricemath_uncertain_wasm.wasm",
] as const;

function run(
  args: readonly string[],
  cwd: string,
): { readonly status: number | null; readonly stdout: string; readonly stderr: string } {
  const result = spawnSync(process.execPath, [script, ...args], { cwd, encoding: "utf8" });
  return { status: result.status, stdout: result.stdout, stderr: result.stderr };
}

function functionIds(text: string): string[] {
  const parsed: unknown = JSON.parse(text);
  if (typeof parsed !== "object" || parsed === null || !("functions" in parsed)) {
    throw new Error("functions.json has no functions");
  }
  const functions = parsed.functions;
  if (!Array.isArray(functions)) throw new Error("functions.json functions is not a list");
  return functions.map((entry: unknown): string => {
    if (
      typeof entry !== "object" ||
      entry === null ||
      !("id" in entry) ||
      typeof entry.id !== "string"
    ) {
      throw new Error("function id is missing");
    }
    return entry.id;
  });
}

function mapIds(source: string): string[] {
  const start = source.indexOf("export const customFunctions = {");
  const end = source.indexOf("} as const;", start);
  if (start < 0 || end < 0) throw new Error("customFunctions map is missing");
  return [...source.slice(start, end).matchAll(/^\s+([A-Z0-9_]+):/gm)].map((match): string => {
    const id = match[1];
    if (id === undefined) throw new Error("map id is missing");
    return id;
  });
}

function stage(): string {
  const dir = mkdtempSync(join(tmpdir(), "uncertain-addin-"));
  cpSync(join(repo, "excel/src"), join(dir, "excel/src"), { recursive: true });
  for (const rel of [
    "excel/generated/functions.json",
    "excel/manifest.xml",
    "excel/package.json",
  ]) {
    mkdirSync(dirname(join(dir, rel)), { recursive: true });
    cpSync(join(repo, rel), join(dir, rel));
  }
  return dir;
}

function staged(check: (dir: string) => void): void {
  const dir = stage();
  try {
    check(dir);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function gateStep(title: string): string {
  const gate = readFileSync(join(repo, "tools/gate.sh"), "utf8");
  const start = gate.indexOf(`step "${title}"`);
  const end = gate.indexOf("\n  step ", start + 1);
  if (start < 0 || end < 0) throw new Error(`missing gate step ${title}`);
  return gate.slice(start, end);
}

// The tool-check functions that tools/gate.sh defines before its first step.
function gateHelpers(): string {
  const gate = readFileSync(join(repo, "tools/gate.sh"), "utf8");
  const start = gate.indexOf("\nfail()");
  const end = gate.indexOf("\nrequire_target()", start);
  if (start < 0 || end < 0) throw new Error("missing gate helper functions");
  return gate.slice(start, end);
}

function bashStep(title: string, cwd: string): SpawnSyncReturns<string> {
  return spawnSync(
    "bash",
    ["-c", `step() { printf '\\n== %s\\n' "$*"; }; ${gateHelpers()}\n${gateStep(title)}`],
    {
      cwd,
      encoding: "utf8",
    },
  );
}

await test("Given the head, when step (a) runs, then check passes and the listed functions are listed", (): void => {
  const listed = functionIds(readFileSync(join(repo, "excel/generated/functions.json"), "utf8"));
  assert.equal(listed.length, 66);
  const result = bashStep("Excel: functions.json matches the JSDoc", repo);
  assert.equal(result.status, 0, result.stderr);
});

await test("Given the base, when step (a) runs, then it fails and names the missing file", (): void => {
  const dir = mkdtempSync(join(tmpdir(), "uncertain-addin-base-"));
  try {
    const result = bashStep("Excel: functions.json matches the JSDoc", dir);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /excel\/tools\/addin\.mjs missing/);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

await test("Given one changed @param text, when --check runs, then it fails and names the function", (): void => {
  staged((dir): void => {
    const source = join(dir, "excel/src/functions.ts");
    const json = join(dir, "excel/generated/functions.json");
    const before = readFileSync(json, "utf8");
    const changed = readFileSync(source, "utf8").replace(
      "@param a First uncertain value, in its original units; no numeric range restriction.",
      "@param a Changed parameter text for the metadata check.",
    );
    assert.notEqual(changed, readFileSync(source, "utf8"));
    writeFileSync(source, changed);
    const result = run(["functions-json", "--check"], dir);
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /COVARIANCE/);
    assert.equal(readFileSync(json, "utf8"), before);
  });
});

await test("Given a missing description or param text, when functions-json runs, then it names the function and writes nothing", (): void => {
  const edits = [
    [" * Returns covariance contributed by shared independent inputs.\n", ""],
    [
      " * @param b Second uncertain value, in its original units; no numeric range restriction.\n",
      " * @param b\n",
    ],
  ] as const;
  for (const [from, to] of edits) {
    staged((dir): void => {
      const source = join(dir, "excel/src/functions.ts");
      const json = join(dir, "excel/generated/functions.json");
      writeFileSync(source, readFileSync(source, "utf8").replace(from, to));
      rmSync(json);
      const result = run(["functions-json"], dir);
      assert.notEqual(result.status, 0);
      assert.match(result.stderr, /COVARIANCE/);
      assert.equal(existsSync(json), false);
    });
  }
});

await test("Given the manifest, when step (d) runs, then check-manifest passes", (): void => {
  const result = bashStep("Excel: manifest check", repo);
  assert.equal(result.status, 0, result.stderr);
});

await test("Given a wrong namespace or a missing resource, when check-manifest runs, then it fails", (): void => {
  const edits = [
    (xml: string): string => xml.replace('DefaultValue="UNCERTAIN"', 'DefaultValue="OTHER"'),
    (xml: string): string =>
      xml.replace(
        "https://localhost:3000/excel/generated/functions.json",
        "https://localhost:3000/excel/missing-resource.js",
      ),
  ];
  for (const edit of edits) {
    staged((dir): void => {
      const manifest = join(dir, "excel/manifest.xml");
      writeFileSync(manifest, edit(readFileSync(manifest, "utf8")));
      const result = run(["check-manifest"], dir);
      assert.notEqual(result.status, 0);
    });
  }
});

await test("Given functions.json, when the register map is read, then it holds every id and no other", (): void => {
  const listed = functionIds(readFileSync(join(repo, "excel/generated/functions.json"), "utf8"));
  const mapped = mapIds(readFileSync(join(repo, "excel/src/register.ts"), "utf8"));
  assert.deepEqual([...mapped].sort(), [...listed].sort());
  assert.equal(new Set(mapped).size, mapped.length);
});

await test("Given no manifest, when build runs, then it fails", (): void => {
  const dir = mkdtempSync(join(tmpdir(), "uncertain-addin-nomanifest-"));
  try {
    mkdirSync(join(dir, "excel"), { recursive: true });
    const result = run(["build", join(dir, "out")], dir);
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /manifest\.xml is missing/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

await test("Given tsc and Node, when build runs, then the out directory holds the add-in files", (): void => {
  const out = mkdtempSync(join(tmpdir(), "uncertain-addin-out-"));
  try {
    const result = run(["build", out], repo);
    assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
    for (const rel of [
      "excel/src/engine.js",
      "excel/src/functions.js",
      "excel/src/register.js",
      "excel/src/functions.html",
      "excel/generated/functions.json",
      "excel/manifest.xml",
      "wasm/js/uncertain.js",
    ]) {
      assert.equal(existsSync(join(out, rel)), true, rel);
    }
    const registerJs = readFileSync(join(out, "excel/src/register.js"), "utf8");
    assert.match(registerJs, /from "\.\.\/\.\.\/wasm\/js\/uncertain\.js"/);
    assert.equal(
      functionIds(readFileSync(join(out, "excel/generated/functions.json"), "utf8")).length,
      66,
    );
    const wasmBuilt = wasmCandidates.some((rel): boolean => existsSync(join(repo, rel)));
    const wasmOut = join(out, "excel/src/ricemath_uncertain_wasm.wasm");
    if (wasmBuilt) assert.equal(existsSync(wasmOut), true);
    else assert.match(result.stdout, /SKIPPED: ricemath_uncertain_wasm\.wasm is not built/);
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
});
