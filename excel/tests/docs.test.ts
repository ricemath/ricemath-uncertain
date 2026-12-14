import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { formatNumber } from "../examples/example.ts";

const docPath = new URL("../../docs/excel.md", import.meta.url);
const sourcePath = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
const document = readFileSync(docPath, "utf8");

function block(text: string, language: string, after = ""): { text: string; line: number } {
  const start = text.indexOf(after);
  assert.notEqual(start, -1, `docs/excel.md: missing ${after}`);
  const fence = `\`\`\`${language}\n`;
  const opening = text.indexOf(fence, start);
  assert.notEqual(opening, -1, `docs/excel.md: missing ${language} block`);
  const body = opening + fence.length;
  const end = text.indexOf("\n```", body);
  assert.notEqual(end, -1, "docs/excel.md: unclosed block");
  return { text: text.slice(body, end) + "\n", line: text.slice(0, body).split("\n").length };
}

function compareLines(actual: string, expected: string, firstLine: number): void {
  const left = actual.split("\n");
  const right = expected.split("\n");
  for (let index = 0; index < Math.max(left.length, right.length); index += 1) {
    assert.equal(left[index], right[index], `docs/excel.md:${String(firstLine + index)}`);
  }
}

await test("Given the head, when the example runs, then its output equals the document", (): void => {
  const wasm = process.env.RICEMATH_UNCERTAIN_WASM;
  assert.ok(wasm, "RICEMATH_UNCERTAIN_WASM must name the compiled module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(sourcePath), wasm],
    { encoding: "utf8", timeout: 10_000 },
  );
  assert.equal(result.status, 0, result.stderr);
  const expected = block(document, "text", marker);
  compareLines(result.stdout, expected.text, expected.line);
});

await test("Given one changed output line, when compared, then failure names its document line", (): void => {
  const expected = block(document, "text", marker);
  const lines = expected.text.split("\n");
  for (const index of [0, 1, lines.length - 2]) {
    const changed = [...lines];
    changed[index] = `${changed[index] ?? ""} changed`;
    const mutated = document.replace(expected.text, changed.join("\n"));
    const altered = block(mutated, "text", marker);
    assert.throws(
      (): void => {
        compareLines(expected.text, altered.text, altered.line);
      },
      {
        message: new RegExp(`docs/excel\\.md:${String(expected.line + index)}\\b`),
      },
    );
  }
});

await test("Given the function sections, when each example runs, then its line is in the output", (): void => {
  const wasm = process.env.RICEMATH_UNCERTAIN_WASM;
  assert.ok(wasm, "RICEMATH_UNCERTAIN_WASM must name the compiled module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(sourcePath), wasm],
    { encoding: "utf8", timeout: 10_000 },
  );
  assert.equal(result.status, 0, result.stderr);
  const printed = result.stdout.split("\n");
  const functions = document.slice(
    document.indexOf("\n## Functions\n"),
    document.indexOf("\n## Errors\n"),
  );
  const names = [...functions.matchAll(/^### `([A-Z_]+)`$/gm)].map((match) => String(match[1]));
  assert.equal(names.length, 7);
  for (const name of names) {
    const start = functions.indexOf(`\n### \`${name}\`\n`);
    const section = functions.slice(start + 1).split("\n### ")[0] ?? "";
    for (const part of [
      "In plain words:",
      "Call:",
      "Inputs:",
      "Result:",
      "Errors:",
      "Example:",
      "Method:",
    ]) {
      assert.ok(section.includes(`**${part}**`), `${name}: ${part}`);
    }
    const example = section.slice(section.indexOf("**Example:**"));
    const shown = block(example, "text").text.trimEnd();
    assert.ok(shown.startsWith(`=UNCERTAIN.${name}(`), name);
    assert.ok(printed.includes(shown), `${name}: example differs from the run`);
  }
  for (const quick of [
    "=UNCERTAIN.ERF(x) | 0.84270079295 +/- 0.0415107497421",
    "=UNCERTAIN.CORRELATED_VALUES({1},{-1}) | #NUM!: Input/value: not_positive_semidefinite",
  ]) {
    assert.ok(printed.includes(quick), quick);
    assert.ok(document.includes(quick), quick);
  }
});

await test("Given the source, when read, then the ts block equals it", (): void => {
  const source = block(document, "ts");
  compareLines(readFileSync(sourcePath, "utf8"), source.text, source.line);
});

await test("Given metadata, when the document is read, then every id has a function row", (): void => {
  const metadata: unknown = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  );
  assert.ok(typeof metadata === "object" && metadata !== null && "functions" in metadata);
  assert.ok(Array.isArray(metadata.functions));
  const entries: readonly unknown[] = metadata.functions;
  for (const entry of entries) {
    assert.ok(typeof entry === "object" && entry !== null && "id" in entry);
    assert.equal(typeof entry.id, "string");
    assert.ok(document.includes(`| [\`UNCERTAIN.${String(entry.id)}\`](#`), String(entry.id));
  }
});

await test("Given the document, when read, then it has the required sections and owner steps", (): void => {
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`\n## ${section}\n`), section);
  }
  assert.match(document, /Owner steps; these are not run by the gate/);
  assert.ok(document.includes("<!-- user-page -->"));
  assert.match(document, /Insert > Add-ins > Upload My Add-in/);
  assert.match(document, /office-addin-manifest validate/);
  assert.doesNotMatch(document, /TODO/);
});

await test("Given numeric edge cases, when formatted, then twelve significant digits are used", (): void => {
  assert.equal(formatNumber(1 / 3), "0.333333333333");
  assert.equal(formatNumber(1.23456789012345e30), "1.23456789012e+30");
  assert.equal(formatNumber(NaN), "NaN");
  assert.equal(formatNumber(Infinity), "Infinity");
  assert.equal(formatNumber(-0), "0");
});

await test("Given README, when read, then the Excel part of the other languages links its document", (): void => {
  const readme = readFileSync(new URL("../../README.md", import.meta.url), "utf8");
  const link = "[docs/excel.md](docs/excel.md)";
  assert.equal(readme.split(link).length, 2);
  const start = readme.indexOf("\n## Other languages\n");
  const end = readme.indexOf("\n## ", start + 1);
  assert.notEqual(start, -1);
  assert.notEqual(end, -1);
  const part = readme
    .slice(start, end)
    .split("\n### ")
    .find((text) => text.startsWith("Excel (Office add-in)\n"));
  assert.ok(part?.includes(link));
});
