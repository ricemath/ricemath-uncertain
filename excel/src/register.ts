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
  correlatedValues,
  correlation,
  covariance,
  covarianceMatrix,
  erf,
  erfc,
  gamma,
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
