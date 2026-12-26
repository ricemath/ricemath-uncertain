import { FitError, RatioError, STATUS, UncertainError } from "../../wasm/js/uncertain.js";
import type { UncertainModule } from "../../wasm/js/uncertain.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
type Engine = Readonly<{ f64: UncertainModule }>;
let current: Engine | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

/** Install the wrapper's double-precision module as the f64 engine. */
export function setEngine(module: UncertainModule): void {
  current = { f64: module };
}

export function engine(): Engine {
  if (!current) throw new Error("Excel engine is not initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (error instanceof RatioError) {
      throw errorFactory(
        error.status === 100 ? "#VALUE!" : "#NUM!",
        `Input/value: ${error.statusName}`,
      );
    }
    if (error instanceof FitError) {
      throw errorFactory(
        error.status === 100 ? "#VALUE!" : "#NUM!",
        `Input/value: ${error.statusName}`,
      );
    }
    if (error instanceof RangeError) throw errorFactory("#NUM!", `Input/value: ${error.message}`);
    if (!(error instanceof UncertainError)) throw error;
    const invalidInput = [
      STATUS.INVALID_STD_DEV,
      STATUS.DIMENSION_MISMATCH,
      STATUS.NON_FINITE_COVARIANCE,
      STATUS.NOT_SYMMETRIC,
      STATUS.NULL_POINTER,
      STATUS.NOT_POSITIVE_SEMIDEFINITE,
      STATUS.NOT_AN_INPUT,
    ].some((status): boolean => status === error.status);
    // Statuses 22 to 26 are the combine errors (empty, non-finite, invalid uncertainty, covariance, work).
    const combineInput = error.status >= 22 && error.status <= 26;
    throw errorFactory(
      invalidInput || combineInput ? "#NUM!" : "#VALUE!",
      `Input/value: ${error.statusName}`,
    );
  }
}
