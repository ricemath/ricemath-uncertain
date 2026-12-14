import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { load, STATUS, UncertainError } from "../../wasm/js/uncertain.js";
import type { Uncertain } from "../../wasm/js/uncertain.js";
import { call, setEngine } from "../src/engine.ts";
import {
  correlatedValues,
  correlation,
  covariance,
  covarianceMatrix,
  erf,
  erfc,
  gamma,
} from "../src/functions.ts";

export function formatNumber(value: number): string {
  return String(Number(value.toPrecision(12)));
}

function cell(formula: string, evaluate: () => number | number[][] | Uncertain): void {
  try {
    const value = evaluate();
    if (Array.isArray(value)) {
      const rows = value.map((row) => `[${row.map(formatNumber).join(",")}]`);
      console.log(`${formula} | [${rows.join(",")}]`);
    } else if (typeof value === "number") {
      console.log(`${formula} | ${formatNumber(value)}`);
    } else {
      try {
        console.log(
          `${formula} | ${formatNumber(value.nominal())} +/- ${formatNumber(value.stdDev())}`,
        );
      } finally {
        value.free();
      }
    }
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  setEngine(await load(readFileSync(path)));
  const inputs = correlatedValues(
    [1, 2],
    [
      [0.01, 0.01],
      [0.01, 0.04],
    ],
  );
  const [x, y] = inputs;
  try {
    if (x === undefined || y === undefined) throw new Error("Expected two inputs");
    console.log("Formula | Value (nominal +/- standard deviation for uncertain results)");
    cell("=UNCERTAIN.COVARIANCE(x,y)", (): number => covariance(x, y));
    cell("=UNCERTAIN.CORRELATION(x,y)", (): number => correlation(x, y));
    cell("=UNCERTAIN.ERF(x)", (): Uncertain => erf(x));
    cell("=UNCERTAIN.ERFC(x)", (): Uncertain => erfc(x));
    cell("=UNCERTAIN.GAMMA(y)", (): Uncertain => gamma(y));
    cell("=UNCERTAIN.COVARIANCE_MATRIX({x,y})", (): number[][] => covarianceMatrix([x, y]));
    cell("=UNCERTAIN.CORRELATED_VALUES({1},{-1})", (): number => {
      const invalid = correlatedValues([1], [[-1]]);
      for (const value of invalid) value.free();
      throw new Error("Expected invalid covariance to fail");
    });
    cell("Internal status demonstration", (): never =>
      call((): never => {
        throw new UncertainError(STATUS.UNKNOWN_ERROR, "unknown_error");
      }),
    );
  } finally {
    for (const input of inputs) input.free();
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
