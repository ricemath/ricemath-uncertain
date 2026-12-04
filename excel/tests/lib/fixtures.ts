import { readFileSync } from "node:fs";

const view = new DataView(new ArrayBuffer(8));

/** Decode 1 to 16 hex digits as little-endian IEEE-754 binary64 bits. */
export function bitsToNumber(hex: string): number {
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
}

/** Encode an f64 as 16 lowercase hex digits. Every NaN is the token `nan`. */
export function numberToBits(value: number): string {
  if (Number.isNaN(value)) return "nan";
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, "0");
}

/**
 * Parse one results field. `-` is none and is never passed to BigInt.
 * A `0x` prefix is optional; `0x-` is rejected before any hex conversion.
 */
export function parseBitsField(field: string): number | null {
  if (field === "-") return null;
  const hex = field.startsWith("0x") || field.startsWith("0X") ? field.slice(2) : field;
  if (hex === "-" || !/^[0-9a-fA-F]{1,16}$/.test(hex)) throw new Error(`bad f64 field: ${field}`);
  return bitsToNumber(hex);
}

export interfacerfacerfacer er er er er er er e  eR lt {
  kind: "core";
  file: string;
  id: number;
  nominal: string;
  stdDev: string;
  mtrx:redolinterfaceterfaceterfaceter eter eter eter eter eter ete e M Car interfaceinterfac terfac terfac terfac terfac terfac terfac terfac terfac Result {
  kind: "r";
  name: string;
 status numbe | nul;
  filds: radonly(numbe | nul)[];
}

export type ResultRecord = CoreResult | MonteCarloResult | RResult;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function parseStatus(field: string): number | null {
  if (field === "-") return null;
  if (!/^-?\d+$/.test(field)) throw new Error(`bad status: ${field}`);
  return Number(field);
}

function parseR(fields: readonly string[]): RResult {
  const name = fields[1];
  const statusField = fields[2];
  if (name === undefined || statusField === undefined) throw new Error("short R line");
  return {
    kind: "r",
    name,
    status: parseStatus(statusField),
    fields: fields.slice(3).map(parseBitsField),
  };
}

function stringList(value: unknown): readonly string[] | undefined {
  if (!Array.isArray(value) || !value.every((item) => typeof item === "string")) return undefined;
  return value;
}

function parseCore(value: Record<string, unknown>): ResultRecord {
  if (typeof value.mc === "string") return { kind: "mc", name: value.mc };
  const matrix = stringList(value.matrix);
  if (
    typeof value.file !== "string" ||
    typeof value.id !== "number" ||
    typeof value.nominal !== "string" ||
    typeof value.std_dev !== "string" ||
    matrix === undefined
  ) {
    throw new Error("bad results object");
  }
  return {
    kind: "core",
    file: value.file,
    id: value.id,
    nominal: value.nominal,
    stdDev: value.std_dev,
    matrix,
  };
}

/** Read `R` lines (f64 bits) and one-line core JSON. Blank lines and `#` lines are skipped. */
export function parseResults(text: string): ResultRecord[] {
  const records: ResultRecord[] = [];
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (line === "" || line.startsWith("#")) continue;
    if (line.startsWith("R\t")) {
      records.push(parseR(line.split("\t")));
      continue;
    }
    if (!line.startsWith("{")) throw new Error(`bad results line: ${line.slice(0, 40)}`);
    const parsed: unknown = JSON.parse(line) as unknown;
    if (!isRecord(parsed)) throw new Error("bad results object");
    records.push(parseCore(parsed));
  }
  return records;
}

export function readResults(path: string): ResultRecord[] {
  return parseResults(readFileSync(path, "utf8"));
}

/** Tab-separated fixture rows. A line whose first character is `#` is a comment. */
export function parseTabFixture(text: string): string[][] {
  const rows: string[][] = [];
  for (const raw of text.split(/\r?\n/)) {
    if (raw === "" || raw.startsWith("#")) continue;
    rows.push(raw.split("\t"));
  }
  return rows;
}
