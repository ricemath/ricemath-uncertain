import { load } from "../../wasm/js/uncertain.js";
import { setEngine, setErrorFactory, type ExcelErrorCode } from "./engine.ts";
import {
  fitGls,
  fitLineWeighted,
  fitLineYork,
  fitLinearModel,
  fitParameters,
  fitPolynomial,
  linePredict,
} from "./fits.ts";
import {
  agreesWithin,
  weightedMean,
  weightedMeanCorrelated,
  weightedMeanOf,
  weightedMeanScaled,
  weightsOfMean,
} from "./combine.ts";
import { ratioInterval, ratioIntervalOf } from "./ratio.ts";
import {
  correlatedValues,
  correlation,
  covariance,
  covarianceMatrix,
  erf,
  erfc,
  gamma,
  exp,
  ln,
  sin,
  tan,
  addValues,
  mulValues,
  powValues,
  log,
  nominal,
  stdDev,
  variance,
  derivative,
  version,
  abs,
  acos,
  acosh,
  asin,
  asinh,
  atan,
  atan2Values,
  atanh,
  cbrt,
  cos,
  cosh,
  divValues,
  exp2,
  expM1,
  hypotValues,
  ln1p,
  log10,
  log2,
  neg,
  powf,
  powi,
  sinh,
  sqrt,
  subValues,
  tanh,
} from "./functions.ts";
import {
  fitLineBayes,
  fitLineBces,
  fitLineScatter,
  fitLineScatterMl,
  lineChi2,
  lineLnLikelihood,
} from "./linefits.ts";

type ErrorCode = "invalidNumber" | "notAvailable" | "invalidValue";

interface ModuleResponse {
  readonly ok: boolean;
  arrayBuffer(): Promise<ArrayBuffer>;
}

declare function fetch(input: string): Promise<ModuleResponse>;

declare const Office:
  | {
      onReady(callback: () => void): void;
    }
  | undefined;

/** Ids passed to CustomFunctions.associate, one entry per metadata function. */
export const customFunctions = {
  COVARIANCE: covariance,
  CORRELATION: correlation,
  COVARIANCE_MATRIX: covarianceMatrix,
  CORRELATED_VALUES: correlatedValues,
  ERF: erf,
  ERFC: erfc,
  GAMMA: gamma,
  FIT_LINE_WEIGHTED: fitLineWeighted,
  FIT_LINE_YORK: fitLineYork,
  FIT_POLYNOMIAL: fitPolynomial,
  FIT_LINEAR_MODEL: fitLinearModel,
  FIT_GLS: fitGls,
  LINE_PREDICT: linePredict,
  FIT_PARAMETERS: fitParameters,
  FIT_LINE_BCES: fitLineBces,
  LINE_CHI2: lineChi2,
  LINE_LN_LIKELIHOOD: lineLnLikelihood,
  FIT_LINE_SCATTER: fitLineScatter,
  FIT_LINE_SCATTER_ML: fitLineScatterMl,
  FIT_LINE_BAYES: fitLineBayes,
  EXP: exp,
  LN: ln,
  SIN: sin,
  TAN: tan,
  ADD: addValues,
  MUL: mulValues,
  POW: powValues,
  LOG: log,
  NOMINAL: nominal,
  STD_DEV: stdDev,
  VARIANCE: variance,
  DERIVATIVE: derivative,
  VERSION: version,
  ABS: abs,
  NEG: neg,
  SQRT: sqrt,
  CBRT: cbrt,
  EXP2: exp2,
  EXP_M1: expM1,
  LN_1P: ln1p,
  LOG10: log10,
  LOG2: log2,
  COS: cos,
  ACOS: acos,
  ASIN: asin,
  ATAN: atan,
  SINH: sinh,
  COSH: cosh,
  TANH: tanh,
  ASINH: asinh,
  ACOSH: acosh,
  ATANH: atanh,
  SUB: subValues,
  DIV: divValues,
  ATAN2: atan2Values,
  HYPOT: hypotValues,
  POWF: powf,
  POWI: powi,
  WEIGHTED_MEAN: weightedMean,
  WEIGHTED_MEAN_SCALED: weightedMeanScaled,
  WEIGHTED_MEAN_CORRELATED: weightedMeanCorrelated,
  WEIGHTS_OF_MEAN: weightsOfMean,
  AGREES_WITHIN: agreesWithin,
  RATIO_INTERVAL: ratioInterval,
  RATIO_INTERVAL_OF: ratioIntervalOf,
  WEIGHTED_MEAN_OF: weightedMeanOf,
} as const;

declare const CustomFunctions: {
  associate(id: string, fn: (typeof customFunctions)[keyof typeof customFunctions]): void;
  readonly Error: new (code: ErrorCode, message: string) => Error;
  readonly ErrorCode: { readonly [Key in ErrorCode]: Key };
};

function wasmUrl(): string {
  const base = import.meta.url;
  return `${base.slice(0, base.lastIndexOf("/") + 1)}ricemath_uncertain_wasm.wasm`;
}

function officeError(code: ExcelErrorCode, message: string): Error {
  const mapped = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  } satisfies Record<ExcelErrorCode, ErrorCode>;
  return new CustomFunctions.Error(mapped[code], message);
}

function associateAll(): void {
  for (const id of Object.keys(customFunctions) as (keyof typeof customFunctions)[]) {
    CustomFunctions.associate(id, customFunctions[id]);
  }
}

async function boot(): Promise<void> {
  const response = await fetch(wasmUrl());
  if (!response.ok) throw new Error("The wasm module next to the page did not load");
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory(officeError);
  associateAll();
}

function install(): void {
  if (typeof Office === "undefined") return;
  Office.onReady((): void => {
    void boot();
  });
}

install();
