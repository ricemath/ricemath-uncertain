/** Without an argument, load the .wasm file packaged next to uncertain.js. */
export declare function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<UncertainModule>;
export declare class Uncertain {
  private constructor();
  nominal(): number;
  stdDev(): number;
  variance(): number;
  clone(): Uncertain;
  free(): void;
  neg(): Uncertain;
  add(b: Uncertain): Uncertain;
  sub(b: Uncertain): Uncertain;
  mul(b: Uncertain): Uncertain;
  div(b: Uncertain): Uncertain;
  pow(b: Uncertain): Uncertain;
  atan2(b: Uncertain): Uncertain;
  hypot(b: Uncertain): Uncertain;
  log(base: number): Uncertain;
  powf(exponent: number): Uncertain;
  powi(exponent: number): Uncertain;
  exp(): Uncertain;
  exp2(): Uncertain;
  expM1(): Uncertain;
  ln(): Uncertain;
  ln1p(): Uncertain;
  log10(): Uncertain;
  log2(): Uncertain;
  sqrt(): Uncertain;
  cbrt(): Uncertain;
  sin(): Uncertain;
  cos(): Uncertain;
  tan(): Uncertain;
  asin(): Uncertain;
  acos(): Uncertain;
  atan(): Uncertain;
  sinh(): Uncertain;
  cosh(): Uncertain;
  tanh(): Uncertain;
  asinh(): Uncertain;
  acosh(): Uncertain;
  atanh(): Uncertain;
  abs(): Uncertain;
  erf(): Uncertain;
  erfc(): Uncertain;
  gamma(): Uncertain;
}
export declare class UncertainError extends Error {
  constructor(status: number, statusName: string);
  readonly status: number;
  readonly statusName: string;
  readonly kind?: number;
  readonly position?: number;
}
export declare class FitError extends Error {
  constructor(status: number);
  readonly status: number;
  readonly statusName: string;
}
export declare class RatioError extends Error {
  constructor(status: number);
  readonly status: number;
  readonly statusName: string;
}
export declare const RATIO_KIND: Readonly<{
  Bounded: 'Bounded';
  Outside: 'Outside';
  AtMost: 'AtMost';
  AtLeast: 'AtLeast';
  Unlimited: 'Unlimited';
}>;
/** Read kind first. A limit that does not exist for the kind is null. */
export interface RatioInterval {
  kind: 'Bounded' | 'Outside' | 'AtMost' | 'AtLeast' | 'Unlimited';
  lower: number | null;
  upper: number | null;
  atMost: number | null;
  atLeast: number | null;
}
export declare const STATUS: Readonly<{
  OK: 0;
  INVALID_STD_DEV: 1;
  DIMENSION_MISMATCH: 2;
  NON_FINITE_COVARIANCE: 3;
  NOT_SYMMETRIC: 4;
  NULL_POINTER: 5;
  PANIC: 6;
  UNKNOWN_ERROR: 7;
  NOT_POSITIVE_SEMIDEFINITE: 8;
  VAR_ID_EXHAUSTED: 9;
  NOT_AN_INPUT: 10;
}>;
export interface McResult {
  samples: number;
  mean: number;
  stdDev: number;
  low: number;
  high: number;
}
export interface CombineResult {
  mean: number;
  uInternal: number;
  chi2: number;
  dof: number;
  birgeRatio: number;
  uExternal: number;
}
export interface FitResult {
  params: number[];
  cov: number[][];
  chi2: number;
  dof: number;
  scale: number;
}
export interface BcesResult {
  params: number[];
  cov: number[][];
  meanX: number;
  meanY: number;
  intrinsicVariance: number;
}
export interface ScatterResult {
  params: number[];
  cov: number[][];
  intrinsicSd: number;
  chi2: number;
  dof: number;
}
export interface ScatterMlResult {
  params: number[];
  cov: number[][];
  intrinsicSd: number;
  intrinsicVariance: number;
  intrinsicVarianceSd: number | null;
  lnLikelihood: number;
}
export interface BayesOptions {
  rho?: number[];
  upperLimit?: boolean[];
  components?: number;
  burnIn?: number;
  samples?: number;
  thin?: number;
  seed?: number | bigint;
  chain?: boolean;
}
export interface BayesResult {
  params: number[];
  cov: number[][];
  scatterMean: number;
  scatterSd: number;
  samples: number;
  chain: number[][] | null;
}
export interface FitOptions {
  scaleByReducedChi2?: boolean;
}
export interface LibmFunctions {
  exp(x: number): number;
  ln(x: number): number;
  sin(x: number): number;
  cos(x: number): number;
}
export interface UncertainModule {
  /** Reads text; parse errors have status 21, kind and a UTF-8 byte position. */
  parse(text: string, options?: { impliedLastDigit?: boolean }): { value: number; uncertainty: number };
  monteCarlo(inputs: Uncertain[], f: (x: Float64Array) => number, samples: number, seed: number | bigint): McResult;
  libm: LibmFunctions;
  create(nominal: number, stdDev: number): Uncertain;
  /** A bigint goes in exactly or is refused with `UncertainError` status 33 (`inexact_integer`). */
  exact(value: number | bigint): Uncertain;
  correlatedValues(nominals: number[], covariance: number[][]): Uncertain[];
  covariance(a: Uncertain, b: Uncertain): number;
  correlation(a: Uncertain, b: Uncertain): number;
  covarianceMatrix(values: Uncertain[]): number[][];
  derivative(value: Uncertain, input: Uncertain): number;
  weightedMean(values: number[], u: number[]): CombineResult;
  weightedMeanScaled(values: number[], u: number[]): CombineResult;
  weightedMeanCorrelated(values: number[], covariance: number[][]): CombineResult;
  weightsOfMean(u: number[]): number[];
  agreesWithin(a: number, uA: number, b: number, uB: number, correlation: number, k: number): boolean;
  ratioInterval(a: number, uA: number, b: number, uB: number, correlation: number, k: number): RatioInterval;
  ratioIntervalOf(a: Uncertain, b: Uncertain, k: number): RatioInterval;
  weightedMeanOf(values: Uncertain[]): { mean: Uncertain; stats: CombineResult };
  fitLineWeighted(x: number[], y: number[], sy: number[], options?: FitOptions): FitResult;
  fitLineYork(x: number[], y: number[], sx: number[], sy: number[], options?: FitOptions & { rho?: number[] }): FitResult;
  fitPolynomial(x: number[], y: number[], sy: number[], degree: number, options?: FitOptions): FitResult;
  fitLinearModel(design: number[][], y: number[], sy: number[], options?: FitOptions): FitResult;
  fitGls(design: number[][], y: number[], covY: number[][], options?: FitOptions): FitResult;
  fitLineBces(x: number[], y: number[], sx: number[], sy: number[], options?: { rho?: number[]; line?: 'y_on_x' | 'x_on_y' | 'bisector' | 'orthogonal' }): BcesResult;
  lineChi2(x: number[], y: number[], sx: number[], sy: number[], params: number[], eps: number, options?: { rho?: number[] }): number;
  lineLnLikelihood(x: number[], y: number[], sx: number[], sy: number[], params: number[], eps: number, options?: { rho?: number[] }): number;
  fitLineScatter(x: number[], y: number[], sx: number[], sy: number[], options?: { rho?: number[]; targetChi2?: number }): ScatterResult;
  fitLineScatterMl(x: number[], y: number[], sx: number[], sy: number[], options?: { rho?: number[] }): ScatterMlResult;
  fitLineBayes(x: number[], y: number[], sx: number[], sy: number[], options?: BayesOptions): BayesResult;
  linePredict(params: number[], cov: number[][], x: number): { value: number; stdDev: number };
  fitParameters(params: number[], cov: number[][]): Uncertain[];
  statusName(status: number): string;
  version(): string;
}
