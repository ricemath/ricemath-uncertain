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
import {
  fitGls,
  fitLineWeighted,
  fitLineYork,
  fitLinearModel,
  fitParameters,
  fitPolynomial,
  linePredict,
} from "../src/fits.ts";
import {
  fitLineBayes,
  fitLineBces,
  fitLineScatter,
  fitLineScatterMl,
  lineChi2,
  lineLnLikelihood,
} from "../src/linefits.ts";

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
    const px = [[0], [1], [2], [3]];
    const py = [[1.1], [2.9], [5.2], [6.8]];
    const ps = [[0.1], [0.1], [0.1], [0.1]];
    const line = fitLineWeighted(px, py, ps);
    const [a = 0, b = 0] = line[0] ?? [];
    const lineParams = [[a], [b]];
    const lineCov = line.slice(1, 3).map((row) => row.slice(0, 2));
    cell("=UNCERTAIN.FIT_LINE_WEIGHTED(x,y,sy)", (): number[][] => line);
    cell("=UNCERTAIN.FIT_LINE_YORK(x,y,sx,sy,{})", (): number[][] =>
      fitLineYork(px, py, ps, ps, []),
    );
    cell("=UNCERTAIN.FIT_POLYNOMIAL(x,y,sy,2)", (): number[][] => fitPolynomial(px, py, ps, 2));
    const design = [
      [1, 0],
      [1, 1],
      [1, 2],
      [1, 3],
    ];
    cell("=UNCERTAIN.FIT_LINEAR_MODEL(design,y,sy)", (): number[][] =>
      fitLinearModel(design, py, ps),
    );
    const covY = [
      [0.01, 0, 0, 0],
      [0, 0.01, 0, 0],
      [0, 0, 0.01, 0],
      [0, 0, 0, 0.01],
    ];
    cell("=UNCERTAIN.FIT_GLS(design,y,covY)", (): number[][] => fitGls(design, py, covY));
    cell("=UNCERTAIN.LINE_PREDICT(params,cov,1.5)", (): number[][] =>
      linePredict(lineParams, lineCov, 1.5),
    );
    cell("=UNCERTAIN.FIT_PARAMETERS(params,cov)", (): number => {
      const values = fitParameters(lineParams, lineCov);
      try {
        return values.reduce((sum, value) => sum + value.stdDev(), 0);
      } finally {
        for (const value of values) value.free();
      }
    });
    const sx0 = [[0], [0], [0], [0], [0], [0]];
    const lx = [[0], [1], [2], [3], [4], [5]];
    const ly = [[0.3], [1.4], [1.6], [3.5], [3.4], [5.4]];
    const ls = [[0.1], [0.1], [0.1], [0.1], [0.1], [0.1]];
    cell("=UNCERTAIN.FIT_LINE_BCES(x,y,sx,sy,{})", (): number[][] =>
      fitLineBces(lx, ly, ls, ls, []),
    );
    cell("=UNCERTAIN.LINE_CHI2(x,y,sx,sy,{},params,0.3)", (): number =>
      lineChi2(lx, ly, sx0, ls, [], [[0], [1]], 0.3),
    );
    cell("=UNCERTAIN.LINE_LN_LIKELIHOOD(x,y,sx,sy,{},params,0.3)", (): number =>
      lineLnLikelihood(lx, ly, sx0, ls, [], [[0], [1]], 0.3),
    );
    cell("=UNCERTAIN.FIT_LINE_SCATTER(x,y,sx,sy,{})", (): number[][] =>
      fitLineScatter(lx, ly, sx0, ls, []),
    );
    cell("=UNCERTAIN.FIT_LINE_SCATTER_ML(x,y,sx,sy,{})", (): number[][] =>
      fitLineScatterMl(lx, ly, sx0, ls, []),
    );
    cell("=UNCERTAIN.FIT_LINE_BAYES(x,y,sx,sy,{},{},400,7)", (): number[][] =>
      fitLineBayes(lx, ly, ls, ls, [], [], 400, 7),
    );
    cell("=UNCERTAIN.FIT_LINE_WEIGHTED(x,y,sy with a 0)", (): number[][] =>
      fitLineWeighted(px, py, [[0], [0.1], [0.1], [0.1]]),
    );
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
