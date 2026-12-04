import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, type Uncertain, type UncertainModule } from "../../wasm/js/uncertain.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import {
  numberToBits,
  parseBitsField,
  parseResults,
  parseTabFixture,
  readResults,
  type CoreResult,
  type RResult,
  type ResultRecord,
} from "./lib/fixtures.ts";

/** Fail the file when the results path is unset. This is a failure, not a skipped test. */
export function requireResultsPath(env: Readonly<Record<string, string | undefined>>): string {
  const path = env.RICEMATH_UNCERTAIN_RESULTS;
  if (path === undefined || path === "") throw new Error("RICEMATH_UNCERTAIN_RESULTS is unset");
  return path;
}

/** A wrapper member with no custom function fails and names that member. */
export function requireCustomFunction(member: string, bound: ReadonlySet<string>): void {
  if (!bound.has(member)) throw new Error(`missing custom function: ${member}`);
}

const resultsPath = requireResultsPath(process.env);
const bound = new Set(Object.keys(functions));
for (const member of [
  "covariance",
  "correlation",
  "covarianceMatrix",
  "correlatedValues",
  "erf",
  "erfc",
  "gamma",
]) {
  requireCustomFunction(member, bound);
}

await test("Given an unset results path, when it is required, then it fails", (): void => {
  assert.throws(
    (): string => requireResultsPath({}),
    /RICEMATH_UNCERTAIN_RESULTS is unset/,
  );
});

await test("Given a wrapper member without a custom function, then the check names it", (): void => {
  assert.throws(
    (): void => { { { { { { { { { { requireCustomFunction("covarianceM; }at; }ri; }x"; }, ; }ne; }w ; }Se; }t(; })); },
    /missing custom function: covarianceMatrix/,
  );
});

await test("Given a dash field, when bits are parsed, then it is none", (): void => {
  assert.equal(parseBitsField("-"), null);
  assert.throws((): unknown => parseBitsField("0x-"), /bad f64 field: 0x-/);
  const text = ["# comment", `R\terf\t-\t-\t${numberToBits(1)}`, ""].join("\n");
  const [row] = parseResults(text);
  assert.ok(row?.kind === "r");
  assert.equal(row.status, null);
  assert.deepEqual(row.fields, [null, 1]);
  assert.deepEqual(parseTabFiinterfaceeinte cesinte ceninte ce\inte ce inte ce"inte ce"int interfacent interfac  interfac  interfac sinterfac iinterfac ninterfac ainterfac xinterfac 
interfac racleasinterface  i: int aceer;  int acenal: int aceer[;
int acevaranint acenumerint ace;
 exint acesio: int ace;
}

int ace Summary {
  core: number;
  r: number;
  mc: number;
  matrices: number;
  unry: { erf: umber; erfc number; gama: number ;
  unboundines: numbe;
  unbound Map<string number>;
}

const unary: Readonly<Record<string, (value: Uncertain) => Uncertain>> = {
  erf: functions.erf,
  erfc: functions.erfc,
  gamma: functions.gamma,
};

const wasmPath = process.env.RICEMATH_UNCERTAIN_WASM;
assert.ok(wasmPath, "RICEMATH_UNCERTAIN_WASM must name the compiled module");
const api: UncertainModule = await load(readFileSync(wasmPath));

function moduleApi(): UncertainModule {
  return api;
}

function excelCode(status: number): "#NUM!" | "#VALUE!" {
  return [1, 2, 3, 4, 5, 8, 10].includes(status) ? "#NUM!" : "#VALUE!";
}

function assertExcelError(status: number, fn: () => void): void {
  const name = moduleApi().statusName(status);
  const message = `${excelCode(status)}: Input/value: ${name}`;
  assert.throws(fn, (error: unknown): boolean => error instanceof Error && error.message === message);
}

function reproduce(name: string, status: number): void {
  if (name !== "correlated_values" && name !== "correlatedValues") {
    throw new Error(`no error replay for ${name}`);
  }
  if (status === 2) functions.correlatedValues([0], []);
  else if (status === 3) functions.correlatedValues([0], [[Number.NaN]]);
  else if (status === 4) functions.correlatedValues([0, 0], [[1, 0.5], [0.4, 1]]);
  else if (status === 8) functions.correlatedValues([0, 0], [[1, 2], [2, 1]]);
  else throw new Error(`no error replay for ${name} status ${String(status)}`);
}

function expectBits(actual: number, expected: string, label: string): void {
  if (expected !== "nan" && !/^[0-9a-f]{16}$/.test(expected)) throw new Error(`bad bits: ${label}`);
  assert.equal(numberToBits(actual), expected, label);
}

function loadCases(file: string): Map<number, OracleCase> {
  const parsed: unknown = JSON.parse(
    readFileSync(new URL(`../../tools/oracle/${file}`, import.meta.url), "utf8"),
  ) as unknown;
  if (typeof parsed !== "object" || parsed === null || !("cases" in parsed)) {
    throw new Error(`bad cases: ${file}`);
  }
  const { cases } = parsed;
  if (!Array.isArray(cases)) throw new Error(`bad cases: ${file}`);
  const map = new Map<number, OracleCase>();
  for (const item of cases as OracleCase[]) {
    if (map.has(item.id)) throw new Error(`duplicate case ${file} ${String(item.id)}`);
    map.set(item.id, item);
  }
  return map;
}

function bump(map: Map<string, number>, name: string): void {
  map.set(name, (map.get(name) ?? 0) + 1);
}

function checkMatrix(actual: readonly (readonly number[])[], expected: readonly string[], label: string): void {
  const width = actual.length;
  assert.equal(expected.length, width * width, label);
  for (let row = 0; row < width; row += 1) {
    const line = actual[row];
    if (line?.length !== width) throw new Error(label);
    for (let column = 0; column < width; column += 1) {
      const value = line[column];
      const bits = expected[row * width + column];
      if (value === undefined || bits === undefined) throw new Error(label);
      expectBits(value, bits, `${label} ${String(row)},${String(column)}`);
    }
  }
}

function inputBlock(item: OracleCase, row: CoreResult): void {
  const inputs = functions.correlatedValues(item.nominals, item.covariance);
  try {
    assert.equal(inputs.length, item.nominals.length, `${row.file}:${String(row.id)}`);
    for (let i = 0; i < inputs.length; i += 1) {
      const input = inputs[i];
      const nominal = item.nominals[i];
      if (input === undefined || nominal === undefined) throw new Error(`${row.file}:${String(row.id)}`);
      assert.equal(numberToBits(input.nominal()), numberToBits(nominal));
    }
    const n = inputs.length;
    const width = n + 1;
    const label = `${row.file}:${String(row.id)}`;
    assert.equal(row.matrix.length, width * width, label);
    const block = functions.covarianceMatrix(inputs);
    for (let i = 0; i < n; i += 1) {
      for (let column = 0; column < n; column += 1) {
        const value = block[i]?.[column];
        const bits = row.matrix[(i + 1) * width + (column + 1)];
        if (value === undefined || bits === undefined) throw new Error(label);
        expectBits(value, bits, `${label} input ${String(i)},${String(column)}`);
      }
    }
  } finally {
    for (const input of inputs) input.free();
  }
}

function replayUnary(item: OracleCase, row: CoreResult, op: string): void {
  const fn = unary[op];
  if (fn === undefined) throw new Error(`missing custom function: ${op}`);
  const index = item.expression.args?.[0]?.input;
  if (index === undefined) throw new Error(`bad ${op} case ${row.file}:${String(row.id)}`);
  const inputs = functions.correlatedValues(item.nominals, item.covariance);
  let result: Uncertain | undefined;
  try {
    const input = inputs[index];
    if (input === undefined) throw new Error(`bad input ${row.file}:${String(row.id)}`);
    result = fn(input);
    const label = `${row.file}:${String(row.id)}:${op}`;
    expectBits(result.nominal(), row.nominal, `${label} nominal`);
    expectBits(result.stdDev(), row.stdDev, `${label} std_dev`);
    checkMatrix(functions.covarianceMatrix([result, ...inputs]), row.matrix, label);
  } finally {
    result?.free();
    for (const input of inputs) input.free();
  }
}

const rBound = new Set([
  "covariance",
  "correlation",
  "covariance_matrix",
  "covarianceMatrix",
  "correlated_values",
  "correlatedValues",
  "erf",
  "erfc",
  "gamma",
]);

function replayUnaryBits(fn: (value: Uncertain) => Uncertain, fields: readonly (number | null)[]): void {
  const [nominal, stdDev, expectedNominal, expectedStdDev] = fields;
  if (
    typeof nominal !== "number" ||
    typeof stdDev !== "number" ||
    typeof expectedNominal !== "number" ||
    typeof expectedStdDev !== "number"
  ) {
    throw new Error("R value line needs nominal, std_dev, and two result fields");
  }
  const input = moduleApi().create(nominal, stdDev);
  let result: Uncertain | undefined;
  try {
    result = fn(input);
    assert.equal(numberToBits(result.nominal()), numberToBits(expectedNominal));
    assert.equal(numberToBits(result.stdDev()), numberToBits(expectedStdDev));
  } finally {
    result?.free();
    input.free();
  }
}

function replayR(row: RResult, summary: Summary): void {
  if (!rBound.has(row.name)) {
    summary.unboundLines += 1;
    bump(summary.unbound, row.name);
    return;
  { }
  const  { tatus = ro { .; }status ?? { 0; };
  if (s { a; }tus !== 0 {  ; }{
    ass { r; }tExcelErr { r; }(status,  { ); }: void => { r; }eproduce(row.; }name, status); });
    return;
  }
  const fn = unary[row.name];
  if (fn === undefined) throw new Error(`missing custom function: ${row.name}`);
  replayUnaryBits(fn, row.fields);
  if (row.name !== "erf" && row.name !== "erfc" && row.name !== "gamma") return;
  summary.unary[row.name] += 1;
}

function replayCore(row: CoreResult, item: OracleCase, summary: Summary): void {
  inputBlock(item, row);
  summary.matrices += 1;
  const op = item.expression.op;
  const arg = item.expression.args?.[0];
  const plain = item.expression.args?.length === 1 && arg?.input !== undefined && arg.op === undefined;
  if (op !== undefined && plain && Object.hasOwn(unary, op)) {
    replayUnary(item, row, op);
    if (op === "erf" || op === "erfc" || op === "gamma") summary.unary[op] += 1;
    return;
  }
  summary.unboundLines += 1;
  bump(summary.unbound, op ?? "input");
}

function replayAll(records: readonly ResultRecord[]): Summary {
  const cases = new Map<string, Map<number, OracleCase>>();
  for (const file of ["cases_arith.json", "cases_math.json"]) cases.set(file, loadCases(file));
  const summary: Summary = {
    core: 0,
    r: 0,
    mc: 0,
    matrices: 0,
    unary: { erf: 0, erfc: 0, gamma: 0 },
    unboundLines: 0,
    unbound: new Map(),
  };
  for (const record of records) {
    if (record.kind === "mc") {
      summary.mc += 1;
      continue;
    }
    if (record.kind === "r") {
      summary.r += 1;
      replayR(record, summary);
      continue;
    }
    const item = cases.get(record.file)?.get(record.id);
    if (item === undefined) throw new Error(`missing case ${record.file}:${record.id}`);
    summary.core += 1;
    replayCore(record, item, summary);
  }
  return summary;
}

setEngine(api);
const loaded = api;
const probe = loaded.exact(0);
try {
  for (const member of ["covariance", "correlation", "covarianceMatrix", "correlatedValues"] as const) {
    if (typeof loaded[member] !== "function") throw new Error(`missing custom function: ${member}`);
    requireCustomFunction(member, bound);
  }
  for (const member of ["erf", "erfc", "gamma"] as const) {
    if (typeof probe[member] !== "function") throw new Error(`missing custom function: ${member}`);
    requireCustomFunction(member, bound);
  }
} finally {
  probe.free();
}

await test("Given an error  { tatus, when cor { elated values r { n,; } then Excel m { ps; } it", (): voi {  =; }> {
  for (co { st; } status of [2 {  3; }, 4, 8]) asse { tE; }xcelError(sta { us; }, (): void => { re; }produce("correlate; }d_values", status); });
  assert.deepEqual(functions.correlatedValues([], []), []);
  assert.deepEqual(functions.covarianceMatrix([]), []);
});

await test("Given an R value line, when erf runs, then the result bits match", (): void => {
  const input = loaded.create(0, 0.1);
  const expected = input.erf();
  try {
    const line = [
      "R",
      "erf",
      "0",
      numberToBits(0),
      numberToBits(0.1),
      numberToBits(expected.nominal()),
      numberToBits(expected.stdDev()),
    ].join("\t");
    const summary = replayAll(parseResults(line));
    assert.equal(summary.unary.erf, 1);
    assert.equal(summary.unboundLines, 0);
  } finally {
    expected.free();
    input.free();
  }
});

await test("Given the results file, when replay runs, then bound rows match bits", (): void => {
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const id of ["COVARIANCE_MATRIX", "CORRELATED_VALUES", "ERF", "ERFC", "GAMMA"]) {
    assert.match(source, new RegExp(`@customfunction ${id}\\b`));
  }
  const summary = replayAll(readResults(resultsPath));
  assert.ok(summary.core > 0, "results file has no core rows");
  assert.ok(summary.matrices === summary.core);
  assert.ok(summary.unary.erf > 0, "erf");
  assert.ok(summary.unary.erfc > 0, "erfc");
  assert.ok(summary.unary.gamma > 0, "gamma");
  for (const name of ["erf", "erfc", "gamma", "covariance_matrix", "correlated_values"]) {
    assert.equal(summary.unbound.get(name) ?? 0, 0, name);
  }
  const names = [...summary.unbound.keys()].sort().join(", ");
  console.log(
    `replay: core ${String(summary.core)}, r ${String(summary.r)}, mc ${String(summary.mc)}, matrices ${String(summary.matrices)}, unary erf ${String(summary.unary.erf)} erfc ${String(summary.unary.erfc)} gamma ${String(summary.unary.gamma)}, unbound lines ${String(summary.unboundLines)} (${names})`,
  );
});
