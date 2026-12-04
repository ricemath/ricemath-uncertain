// Custom-function metadata, manifest check, and add-in build. Node's standard library only.
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";

const buildFiles = new Set([
  "excel/src/engine.js",
  "excel/src/functions.js",
  "excel/src/register.js",
  "excel/src/functions.html",
  "excel/generated/functions.json",
  "excel/manifest.xml",
  "wasm/js/uncertain.js",
]);

function fail(message) {
  process.stderr.write(`${message}\n`);
  process.exit(1);
}

function read(path) {
  return readFileSync(join(process.cwd(), path), "utf8");
}

function excelType(tsType) {
  const compact = tsType.replace(/\s+/g, "");
  const dimensionality = compact.includes("[]") ? "matrix" : "scalar";
  const base = compact.replace(/readonly/g, "").replace(/[[\]()]/g, "");
  const primitive = base === "number" || base === "string" || base === "boolean";
  return { type: primitive ? base : "any", dimensionality };
}

function summary(block) {
  const parts = [];
  for (const line of block.split("\n").slice(1, -1)) {
    const body = line.replace(/^\s*\*\s?/, "").trim();
    if (body.startsWith("@")) break;
    if (body) parts.push(body);
  }
  return parts.join(" ");
}

function parameters(block, id) {
  const found = [];
  for (const line of block.split("\n")) {
    const match = line.match(/@param\s+(\S+)(?:\s+(.*))?/);
    if (!match) continue;
    const description = (match[2] ?? "").trim();
    if (!description) fail(`${id}: @param ${match[1]} has no text`);
    found.push({ name: match[1], description });
  }
  return found;
}

function signatureParameters(list, id) {
  const parts = [];
  let depth = 0;
  let current = "";
  for (const char of list) {
    if ("([{".includes(char)) depth += 1;
    if (")]}".includes(char)) depth -= 1;
    if (char === "," && depth === 0) {
      parts.push(current);
      current = "";
    } else current += char;
  }
  if (current.trim()) parts.push(current);
  return parts.map((part) => {
    const match = part.trim().match(/^(\w+)\??\s*:\s*([\s\S]+)$/);
    if (!match) fail(`${id}: parameter ${part.trim()} is not name: type`);
    return { name: match[1], type: match[2].trim() };
  });
}

function parseFile(path) {
  const text = read(path);
  const functions = [];
  for (const block of text.matchAll(/\/\*\*[\s\S]*?\*\//g)) {
    if (!block[0].includes("@customfunction")) continue;
    const id = block[0].match(/@customfunction\s+(\S+)/)?.[1] ?? "";
    if (!id) fail(`${path}: @customfunction has no id`);
    const description = summary(block[0]);
    if (!description) fail(`${id}: missing description`);
    const documented = parameters(block[0], id);
    const after = text.slice((block.index ?? 0) + block[0].length);
    const signature = after.match(/^\s*export function (\w+)\s*\(([\s\S]*?)\)\s*:\s*([^{\n]+)/);
    if (!signature) fail(`${id}: missing signature`);
    const typed = signatureParameters(signature[2], id);
    if (typed.length !== documented.length)
      fail(`${id}: parameter list does not match the signature`);
    functions.push({
      id,
      name: id,
      description,
      parameters: documented.map((param, index) => {
        const field = typed[index];
        if (!field || field.name !== param.name) {
          fail(`${id}: @param ${param.name} does not match the signature`);
        }
        return { name: param.name, description: param.description, ...excelType(field.type) };
      }),
      result: excelType(signature[3].trim()),
    });
  }
  return functions;
}

function metadataText() {
  const functions = readdirSync(join(process.cwd(), "excel/src"))
    .filter((name) => name.endsWith(".ts") && !name.endsWith(".d.ts"))
    .sort()
    .flatMap((name) => parseFile(join("excel/src", name)));
  return `${JSON.stringify({ functions }, null, 2)}\n`;
}

function functionId(lines, index) {
  for (let line = index; line >= 0; line -= 1) {
    const match = lines[line]?.match(/"id": "([^"]+)"/);
    if (match) return match[1];
  }
  return "functions.json";
}

function functionsJson(check) {
  const text = metadataText();
  const path = join(process.cwd(), "excel/generated/functions.json");
  if (!check) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
    return;
  }
  if (!existsSync(path)) fail("excel/generated/functions.json:1: functions.json: missing");
  const actual = readFileSync(path, "utf8").split("\n");
  const expected = text.split("\n");
  const count = Math.max(actual.length, expected.length);
  for (let index = 0; index < count; index += 1) {
    if (actual[index] === expected[index]) continue;
    const id = functionId(expected, index);
    fail(
      `excel/generated/functions.json:${index + 1}: ${id}: expected ${expected[index] ?? ""} found ${actual[index] ?? ""}`,
    );
  }
}

function wellFormed(xml) {
  const pattern = /<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<\/[\w:.-]+\s*>|<([\w:.-]+)([^>]*)>|[^<]+/g;
  const stack = [];
  let cursor = 0;
  for (const match of xml.matchAll(pattern)) {
    if (match.index !== cursor) return `not well formed at ${cursor}`;
    cursor = match.index + match[0].length;
    const token = match[0];
    if (token.startsWith("<!--") || token.startsWith("<?") || !token.startsWith("<")) continue;
    if (token.startsWith("</")) {
      const name = token.slice(2, -1).trim();
      if (stack.pop() !== name) return `mismatched end tag ${name}`;
      continue;
    }
    const raw = match[2] ?? "";
    const self = raw.endsWith("/");
    const attrs = (self ? raw.slice(0, -1) : raw).trim();
    if (attrs && !/^([\w:.-]+\s*=\s*("[^"]*"|'[^']*')\s*)+$/.test(attrs)) {
      return `bad attributes on ${match[1] ?? "tag"}`;
    }
    if (!self) stack.push(match[1] ?? "");
  }
  if (cursor !== xml.length) return `not well formed at ${cursor}`;
  if (stack.length) return `unclosed ${stack[stack.length - 1] ?? ""}`;
  return "";
}

function resourcePaths(xml) {
  return [...xml.matchAll(/https:\/\/localhost:3000\/([^"'<\s]+)/g)].map((match) => match[1] ?? "");
}

function checkManifest() {
  if (!existsSync(join(process.cwd(), "excel/manifest.xml")))
    fail("manifest: excel/manifest.xml is missing");
  const xml = read("excel/manifest.xml");
  const formed = wellFormed(xml);
  if (formed) fail(`manifest: ${formed}`);
  const id = xml.match(/<Id>([^<]+)<\/Id>/)?.[1]?.trim() ?? "";
  if (!/^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$/.test(id)) {
    fail("manifest: Id is not a GUID");
  }
  const version = xml.match(/<Version>([^<]+)<\/Version>/)?.[1]?.trim() ?? "";
  const pkg = JSON.parse(read("excel/package.json"));
  const expected = `${pkg.version}.0`;
  if (version !== expected) fail(`manifest: Version is ${version}, expected ${expected}`);
  const namespace = xml.match(/<bt:String\b([^>]*\bid="Functions\.Namespace"[^>]*)\/?>/);
  const value = namespace?.[1]?.match(/\bDefaultValue="([^"]*)"/)?.[1] ?? "";
  if (value !== "UNCERTAIN")
    fail(`manifest: namespace is ${value || "missing"}, expected UNCERTAIN`);
  for (const path of resourcePaths(xml)) {
    if (!buildFiles.has(path)) fail(`manifest: missing resource ${path}`);
  }
}

function copyTo(out, rel) {
  const source = join(process.cwd(), rel);
  if (!existsSync(source)) fail(`build: missing ${rel}`);
  const destination = join(out, rel);
  mkdirSync(dirname(destination), { recursive: true });
  copyFileSync(source, destination);
}

function copyWasm(out) {
  const candidates = [
    "target/wasm/ricemath_uncertain_wasm.wasm",
    "target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm",
    "target/wasm32-unknown-unknown/debug/ricemath_uncertain_wasm.wasm",
  ];
  const found = candidates.find((rel) => existsSync(join(process.cwd(), rel)));
  if (!found) {
    process.stdout.write("SKIPPED: ricemath_uncertain_wasm.wasm is not built\n");
    return;
  }
  const destination = join(out, "excel/src/ricemath_uncertain_wasm.wasm");
  mkdirSync(dirname(destination), { recursive: true });
  copyFileSync(join(process.cwd(), found), destination);
}

function compile(out) {
  const result = spawnSync(
    "tsc",
    ["-p", "excel/tsconfig.json", "--outDir", out, "--rootDir", process.cwd(), "--pretty", "false"],
    { cwd: process.cwd(), encoding: "utf8" },
  );
  if (result.status === 0) return;
  process.stderr.write(result.stdout ?? "");
  process.stderr.write(result.stderr ?? "");
  process.exit(result.status ?? 1);
}

function build(outDir) {
  if (!existsSync(join(process.cwd(), "excel/manifest.xml")))
    fail("build: manifest.xml is missing");
  const text = metadataText();
  const out = resolve(process.cwd(), outDir);
  compile(out);
  copyTo(out, "wasm/js/uncertain.js");
  copyTo(out, "excel/src/functions.html");
  copyTo(out, "excel/manifest.xml");
  const jsonPath = join(out, "excel/generated/functions.json");
  mkdirSync(dirname(jsonPath), { recursive: true });
  writeFileSync(jsonPath, text);
  copyWasm(out);
  for (const path of resourcePaths(readFileSync(join(out, "excel/manifest.xml"), "utf8"))) {
    if (!existsSync(join(out, path))) fail(`build: missing manifest file ${path}`);
  }
}

const [command, arg, extra] = process.argv.slice(2);
if (extra !== undefined) fail("usage: functions-json [--check] | check-manifest | build <out>");
if (command === "functions-json") {
  if (arg !== undefined && arg !== "--check") fail("usage: functions-json [--check]");
  functionsJson(arg === "--check");
} else if (command === "check-manifest") {
  if (arg !== undefined) fail("usage: check-manifest");
  checkManifest();
} else if (command === "build") {
  if (!arg) fail("usage: build <out>");
  build(arg);
} else fail("usage: functions-json [--check] | check-manifest | build <out>");
