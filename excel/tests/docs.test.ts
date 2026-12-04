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
    assert.throws((): void => compareLines(expected.text, altered.text, altered.line), {
      message: new RegExp(`docs/excel\\.md:${String(expected.line + index)}\\b`),
    });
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
    assert.ok(document.includes(`| \`UNCERTAIN.${String(entry.id)}\` |`), String(entry.id));
  }
});

await test("Given the document, when read, then it has the required sections and owner steps", (): void => {
  for (const section of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(document.includes(`\n## ${section}\n`), section);
  }
  assert.match(document, /Owner steps; these are not run by the gate/);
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

await test("Given README, when the added bullet is removed, then it equals the base", (): void => {
  const result = spawnSync("git", ["show", "HEAD:README.md"], {
    encoding: "utf8",
    timeout: 10_000,
  });
  assert.equal(result.status, 0, result.stderr);
  const readme = readFileSync(new URL("../../README.md", import.meta.url), "utf8");
  const bullet = "- [Excel add-in](docs/excel.md)\n";
  assert.equal(readme.split(bullet).length, 2);
  // HEAD may already include this documentation when the gate runs after a commit.
  const base = result.stdout.includes(bullet) ? result.stdout.replace(bullet, "") : result.stdout;
  assert.equal(readme.replace(bullet, ""), base);
});
