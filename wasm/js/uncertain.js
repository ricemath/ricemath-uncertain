/**
 * @typedef {import('./uncertain.d.ts').UncertainModule} UncertainModule
 * @typedef {import('./uncertain.d.ts').Uncertain} PublicUncertain
 * @typedef {Uncertain & PublicUncertain} UncertainValue
 * @typedef {Uncertain & Record<string, (this: Uncertain) => UncertainValue>} UnaryPrototype
 * @typedef {Uncertain & Record<string, (this: Uncertain) => number>} GetterPrototype
 * @typedef {Uncertain & Record<string,
 *   (this: Uncertain, b: PublicUncertain) => UncertainValue>} BinaryPrototype
 * @typedef {Uncertain & Record<string,
 *   (this: Uncertain, argument: number) => UncertainValue>} ScalarPrototype
 * @typedef {(source: ArrayBuffer | ArrayBufferView | WebAssembly.Module,
 *   imports: WebAssembly.Imports) => Promise<WebAssembly.Instance |
 *   WebAssembly.WebAssemblyInstantiatedSource>} Instantiate
 * @typedef {(...args: number[]) => number} ScalarExport
 * @typedef {WebAssembly.Exports & {
 *   memory: WebAssembly.Memory,
 *   rm_uncertain_parse: (text: number, length: number, implied: number, value: number,
 *     uncertainty: number, kind: number, position: number) => number,
 *   rm_uncertain_free: (pointer: number) => void,
 *   rm_uncertain_status_name: (status: number) => number,
 *   rm_uncertain_version: () => number,
 *   rm_uncertain_correlated_values: (inputs: number, matrix: number,
 *     count: number, out: number) => number,
 *   rm_uncertain_covariance_matrix: (inputs: number, count: number, out: number) => number,
 *   rm_uncertain_weighted_mean_correlated: (values: number, cov: number, n: number, work: number,
 *     workLength: number, out: number) => number,
 *   rm_uncertain_weights_of_mean: (u: number, n: number, out: number) => number,
 *   rm_uncertain_agrees_within: (a: number, uA: number, b: number, uB: number, r: number,
 *     k: number, out: number) => number,
 *   rm_uncertain_weighted_mean_of: (values: number, n: number, out: number, stats: number) => number,
 *   rm_wasm_alloc: (size: number) => number,
 *   rm_wasm_free: (pointer: number, size: number) => void,
 *   rm_wasm_monte_carlo: (inputs: number, count: number, callback: number,
 *     samples: number, seed: bigint, out: number) => number,
 *   rm_wasm_ratio_interval: (a: number, uA: number, b: number, uB: number, correlation: number,
 *     k: number, out: number) => number,
 *   rm_wasm_fit_line_weighted: (x: number, y: number, sy: number, n: number, scale: number, out: number) => number,
 *   rm_wasm_fit_line_york: (x: number, y: number, sx: number, sy: number, rho: number, n: number,
 *     scale: number, out: number) => number,
 *   rm_wasm_fit_polynomial: (x: number, y: number, sy: number, n: number, degree: number,
 *     scale: number, out: number) => number,
 *   rm_wasm_fit_linear_model: (design: number, p: number, y: number, sy: number, n: number,
 *     scale: number, out: number) => number,
 *   rm_wasm_fit_gls: (design: number, p: number, y: number, covY: number, n: number,
 *     scale: number, out: number) => number,
 *   rm_wasm_fit_line_bces: (x: number, y: number, sx: number, sy: number, rho: number, n: number,
 *     line: number, out: number) => number,
 *   rm_wasm_line_chi2: (x: number, y: number, sx: number, sy: number, rho: number, n: number,
 *     a: number, b: number, eps: number, out: number) => number,
 *   rm_wasm_line_ln_likelihood: (x: number, y: number, sx: number, sy: number, rho: number, n: number,
 *     a: number, b: number, eps: number, out: number) => number,
 *   rm_wasm_fit_line_scatter: (x: number, y: number, sx: number, sy: number, rho: number, n: number,
 *     out: number) => number,
 *   rm_wasm_line_scatter_at_chi2: (x: number, y: number, sx: number, sy: number, rho: number, n: number,
 *     target: number, out: number) => number,
 *   rm_wasm_fit_line_scatter_ml: (x: number, y: number, sx: number, sy: number, rho: number, n: number,
 *     out: number) => number,
 *   rm_wasm_fit_line_bayes: (x: number, y: number, sx: number, sy: number, rho: number, upper: number,
 *     n: number, components: number, burnIn: number, samples: number, thin: number, seed: bigint,
 *     chain: number, out: number) => number,
 *   rm_wasm_line_predict: (params: number, cov: number, x: number, out: number) => number,
 *   rm_wasm_libm_exp: (x: number) => number,
 *   rm_wasm_libm_ln: (x: number) => number,
 *   rm_wasm_libm_sin: (x: number) => number,
 *   rm_wasm_libm_cos: (x: number) => number,
 * }} WasmState
 */
const stateKey = Symbol('module');
const handleKey = Symbol('handle');
export const STATUS = Object.freeze({
  OK: 0, INVALID_STD_DEV: 1, DIMENSION_MISMATCH: 2, NON_FINITE_COVARIANCE: 3,
  NOT_SYMMETRIC: 4, NULL_POINTER: 5, PANIC: 6, UNKNOWN_ERROR: 7,
  NOT_POSITIVE_SEMIDEFINITE: 8, VAR_ID_EXHAUSTED: 9, NOT_AN_INPUT: 10,
});
export class UncertainError extends Error {
  /** @param {number} status @param {string} statusName */
  constructor(status, statusName) {
    super(`${statusName} (status ${status})`);
    this.name = 'UncertainError';
    this.status = status;
    this.statusName = statusName;
    /** Parse error kind, as numbered by the C API. @type {number | undefined} */
    this.kind = undefined;
    /** Parse error position in UTF-8 bytes. @type {number | undefined} */
    this.position = undefined;
  }
}
const FIT_STATUS_NAMES = ['ok', 'too_few_points', 'dimension_mismatch', 'non_finite', 'invalid_uncertainty',
  'singular', 'not_positive_definite', 'work_too_small', 'no_degrees_of_freedom', 'no_convergence'];
/** Thrown by the fit functions. `status` 1 to 9 follows the Rust FitError order; 100 is a null pointer. */
export class FitError extends Error {
  /** @param {number} status */
  constructor(status) {
    const statusName = FIT_STATUS_NAMES[status] ?? 'null_pointer';
    super(`${statusName} (fit status ${status})`);
    this.name = 'FitError';
    this.status = status;
    this.statusName = statusName;
  }
}
const RATIO_STATUS_NAMES = ['ok', 'non_finite', 'negative_std_dev', 'invalid_correlation', 'invalid_factor',
  'zero_denominator', 'unknown'];
/** The kinds of a ratio interval, in the order of the Rust enum RatioInterval. */
export const RATIO_KIND = Object.freeze({
  Bounded: 'Bounded', Outside: 'Outside', AtMost: 'AtMost', AtLeast: 'AtLeast', Unlimited: 'Unlimited',
});
const ratioKinds = [RATIO_KIND.Bounded, RATIO_KIND.Outside, RATIO_KIND.AtMost, RATIO_KIND.AtLeast, RATIO_KIND.Unlimited];
/** Thrown by ratioInterval. `status` 1 to 5 follows the Rust RatioError order; 100 is a null pointer. */
export class RatioError extends Error {
  /** @param {number} status */
  constructor(status) {
    const statusName = status === 100 ? 'null_pointer' : (RATIO_STATUS_NAMES[status] ?? 'unknown');
    super(`${statusName} (ratio status ${status})`);
    this.name = 'RatioError';
    this.status = status;
    this.statusName = statusName;
  }
}
/** @param {WasmState} state @param {number} pointer @returns {string} */
function stringAt(state, pointer) {
  let text = '';
  for (let byte; (byte = new DataView(state.memory.buffer).getUint8(pointer++)) !== 0;) {
    text += String.fromCharCode(byte);
  }
  return text;
}
/** @param {WasmState} state @param {number} status @returns {void} */
function check(state, status) {
  if (status !== STATUS.OK) {
    throw new UncertainError(status, stringAt(state, state.rm_uncertain_status_name(status) >>> 0));
  }
}
/**
 * @template T
 * @param {WasmState} state @param {number} bytes
 * @param {(pointer: number) => T} use @returns {T}
 */
function area(state, bytes, use) {
  const size = Math.max(bytes, 8);
  if (!Number.isSafeInteger(size) || size > 0xffffffff) check(state, STATUS.DIMENSION_MISMATCH);
  const pointer = state.rm_wasm_alloc(size) >>> 0;
  if (!pointer) check(state, STATUS.NULL_POINTER);
  try { return use(pointer); } finally { state.rm_wasm_free(pointer, size); }
}
/** @param {WasmState} state @param {unknown} value @returns {number} */
function handle(state, value) {
  if (!(value instanceof Uncertain) || value[stateKey] !== state) {
    throw new TypeError('Expected an Uncertain from the same module');
  }
  return value[handleKey];
}
/** @overload
 * @param {WasmState} state @param {string} name @param {number[]} args
 * @param {true} [owned] @returns {UncertainValue}
 */
/** @overload
 * @param {WasmState} state @param {string} name @param {number[]} args
 * @param {false} owned @returns {number}
 */
/**
 * @param {WasmState} state @param {string} name @param {number[]} args
 * @param {boolean} [owned] @returns {UncertainValue | number}
 */
function call(state, name, args, owned = true) {
  return area(state, 8, (out) => {
    check(state, /** @type {ScalarExport} */ (state[`rm_uncertain_${name}`])(...args, out));
    return owned ? /** @type {UncertainValue} */ (new Uncertain(state, new DataView(state.memory.buffer).getUint32(out, true)))
      : new DataView(state.memory.buffer).getFloat64(out, true);
  });
}
/** An owned value; free every result explicitly. State and handle are internal. */
export class Uncertain {
  /** @param {WasmState} state @param {number} pointer */
  constructor(state, pointer) { this[stateKey] = state; this[handleKey] = pointer; }
  /** @returns {void} */
  free() {
    if (this[handleKey] !== 0) this[stateKey].rm_uncertain_free(this[handleKey]);
    this[handleKey] = 0;
  }
}
// These tables install the methods described by PublicUncertain on every owned value.
const unary = {
  clone: 'clone', neg: 'neg', exp: 'exp', exp2: 'exp2', expM1: 'exp_m1',
  ln: 'ln', ln1p: 'ln_1p', log10: 'log10', log2: 'log2', sqrt: 'sqrt', cbrt: 'cbrt',
  sin: 'sin', cos: 'cos', tan: 'tan', asin: 'asin', acos: 'acos', atan: 'atan',
  sinh: 'sinh', cosh: 'cosh', tanh: 'tanh', asinh: 'asinh', acosh: 'acosh',
  atanh: 'atanh', abs: 'abs', erf: 'erf', erfc: 'erfc', gamma: 'gamma',
};
for (const [js, c] of Object.entries(unary)) {
  /** @returns {UncertainValue} */
  /** @type {UnaryPrototype} */ (Uncertain.prototype)[js] = function () { return call(this[stateKey], c, [this[handleKey]]); };
}
for (const [js, c] of Object.entries({ nominal: 'nominal', stdDev: 'std_dev', variance: 'variance' })) {
  /** @returns {number} */
  /** @type {GetterPrototype} */ (Uncertain.prototype)[js] = function () { return call(this[stateKey], c, [this[handleKey]], false); };
}
for (const name of ['add', 'sub', 'mul', 'div', 'pow', 'atan2', 'hypot']) {
  /** @param {PublicUncertain} b @returns {UncertainValue} */
  /** @type {BinaryPrototype} */ (Uncertain.prototype)[name] = function (b) { return call(this[stateKey], name, [this[handleKey], handle(this[stateKey], b)]); };
}
for (const name of ['log', 'powf', 'powi']) {
  /** @param {number} argument @returns {UncertainValue} */
  /** @type {ScalarPrototype} */ (Uncertain.prototype)[name] = function (argument) {
    if (name === 'powi' && (!Number.isInteger(argument) || argument < -2147483648 || argument > 2147483647)) {
      throw new RangeError('Exponent must be an i32 integer');
    }
    return call(this[stateKey], name, [this[handleKey], argument]);
  };
}
/** Copy number arrays into module memory, then call use with their pointers (0 for null).
 * @template T
 * @param {WasmState} state @param {(ArrayLike<number> | null)[]} arrays
 * @param {(pointers: number[]) => T} use @returns {T}
 */
function withArrays(state, arrays, use, pointers = /** @type {number[]} */ ([])) {
  const index = pointers.length;
  if (index === arrays.length) return use(pointers);
  const values = arrays[index];
  if (values === null) return withArrays(state, arrays, use, [...pointers, 0]);
  return area(state, values.length * 8, (pointer) => {
    const view = new DataView(state.memory.buffer);
    for (let i = 0; i < values.length; i++) view.setFloat64(pointer + i * 8, Number(values[i]), true);
    return withArrays(state, arrays, use, [...pointers, pointer]);
  });
}
/** Run an exported fit function and read its result: parameters, covariance rows, chi2, dof, scale.
 * @param {WasmState} state @param {string} _name @param {(ArrayLike<number> | null)[]} arrays
 * @param {(pointers: number[], out: number) => number} run @param {number} p
 * @returns {import('./uncertain.d.ts').FitResult}
 */
function fitCall(state, _name, arrays, run, p) {
  return withArrays(state, arrays, (pointers) => area(state, (p + p * p + 3) * 8, (out) => {
    const status = run(pointers, out);
    if (status !== 0) throw new FitError(status);
    const v = new Float64Array(state.memory.buffer, out, p + p * p + 3).slice();
    return {
      params: Array.from(v.subarray(0, p)),
      cov: Array.from({ length: p }, (_, i) => Array.from(v.subarray(p + i * p, p + (i + 1) * p))),
      chi2: v[p + p * p], dof: v[p + p * p + 1], scale: v[p + p * p + 2],
    };
  }));
}
/** Run an exported line-fit function with `outLength` result doubles; returns a copy of them.
 * @param {WasmState} state @param {(ArrayLike<number> | null)[]} arrays
 * @param {number} outLength @param {(pointers: number[], out: number) => number} run
 * @returns {Float64Array}
 */
function rawCall(state, arrays, outLength, run) {
  return withArrays(state, arrays, (pointers) => area(state, outLength * 8, (out) => {
    const status = run(pointers, out);
    if (status !== 0) throw new FitError(status);
    return new Float64Array(state.memory.buffer, out, outLength).slice();
  }));
}
/** The first six numbers of a line-fit result as parameters and covariance rows.
 * @param {Float64Array} v @returns {{ params: number[], cov: number[][] }} */
function lineParams(v) {
  return { params: [v[0], v[1]], cov: [[v[2], v[3]], [v[4], v[5]]] };
}
const bcesLines = { y_on_x: 0, x_on_y: 1, bisector: 2, orthogonal: 3 };
/** Fail with dimension_mismatch unless every array has the length n.
 * @param {number} n @param {(ArrayLike<number> | undefined)[]} arrays @returns {void} */
function sameLength(n, ...arrays) {
  if (arrays.some((a) => a !== undefined && a.length !== n)) throw new FitError(2);
}
/** Flatten a list of rows. @param {number[][]} rows @returns {number[]} */
const flat = (rows) => rows.flat();
/** Read a combine result (48 bytes: mean, u_internal, chi2, dof as u32, birge_ratio, u_external).
 * @param {WasmState} state @param {number} at @returns {import('./uncertain.d.ts').CombineResult} */
function readCombine(state, at) {
  const view = new DataView(state.memory.buffer);
  return {
    mean: view.getFloat64(at, true), uInternal: view.getFloat64(at + 8, true), chi2: view.getFloat64(at + 16, true),
    dof: view.getUint32(at + 24, true), birgeRatio: view.getFloat64(at + 32, true), uExternal: view.getFloat64(at + 40, true),
  };
}
/** Call a plain weighted mean export on values and uncertainties of one length.
 * @param {WasmState} state @param {string} name @param {number[]} values @param {number[]} u
 * @returns {import('./uncertain.d.ts').CombineResult} */
function combinePlain(state, name, values, u) {
  if (values.length !== u.length) check(state, STATUS.DIMENSION_MISMATCH);
  return withArrays(state, [values, u], ([pv, pu]) => area(state, 48, (out) => {
    check(state, /** @type {ScalarExport} */ (state[`rm_uncertain_${name}`])(pv, pu, values.length, out));
    return readCombine(state, out);
  }));
}
/** File name of the module that the npm package ships next to this file. */
const packagedModule = 'ricemath_uncertain_wasm.wasm';
/** Read the packaged module: the file system in Node, fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(packagedModule, import.meta.url);
  if (url.protocol === 'file:') {
    const [{ readFile }, { fileURLToPath }] = await Promise.all([import('node:fs/promises'), import('node:url')]);
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}
/** Instantiate an independent module with a host callback table.
 * With no argument, load the module packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<UncertainModule>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const callbacks = /** @type {Map<number, (values: Float64Array) => number>} */ (new Map()),
    errors = /** @type {Map<number, unknown>} */ (new Map());
  let nextCallback = 1;
  /** @param {number} id @param {number} ptr @param {number} n @returns {number} */
  const rm_wasm_host_call = (id, ptr, n) => {
    id >>>= 0;
    if (errors.has(id)) return NaN;
    try {
      const values = new Float64Array(state.memory.buffer, ptr >>> 0, n >>> 0).slice();
      return Number(/** @type {(values: Float64Array) => number} */ (callbacks.get(id))(values));
    } catch (error) {
      errors.set(id, error);
      return NaN;
    }
  };
  // The two instantiate overloads return different shapes for bytes and compiled modules.
  const result = await /** @type {Instantiate} */ (WebAssembly.instantiate)(source, { env: { rm_wasm_host_call } });
  const state = /** @type {WasmState} */ (/** @type {unknown} */ (
    (result instanceof WebAssembly.Instance ? result : result.instance).exports));
  return {
    /** Portable scalar math for callbacks that need bit equality with Rust.
     * @type {import('./uncertain.d.ts').LibmFunctions} */
    libm: Object.freeze({
      exp: (/** @type {number} */ x) => state.rm_wasm_libm_exp(x), ln: (/** @type {number} */ x) => state.rm_wasm_libm_ln(x),
      sin: (/** @type {number} */ x) => state.rm_wasm_libm_sin(x), cos: (/** @type {number} */ x) => state.rm_wasm_libm_cos(x),
    }),
    /** Propagate normal inputs through a synchronous callback; rethrow its first error.
     * @param {PublicUncertain[]} inputs @param {(x: Float64Array) => number} f
     * @param {number} samples @param {number | bigint} seed
     * @returns {import('./uncertain.d.ts').McResult} */
    monteCarlo(inputs, f, samples, seed) {
      if (!Number.isInteger(samples) || samples < 0 || samples > 0xffffffff) {
        throw new RangeError('Samples must be a u32 integer');
      }
      if (typeof f !== 'function') throw new TypeError('Expected a callback function');
      if (nextCallback > 0xffffffff) throw new RangeError('Callback ids exhausted');
      const id = nextCallback++, handles = inputs.map((value) => handle(state, value));
      callbacks.set(id, f);
      try {
        return area(state, handles.length * 4, (pointers) => area(state, 32, (out) => {
          handles.forEach((value, i) => new DataView(state.memory.buffer).setUint32(pointers + i * 4, value, true));
          const status = state.rm_wasm_monte_carlo(pointers, handles.length, id, samples,
            BigInt.asUintN(64, BigInt(seed)), out);
          if (errors.has(id)) throw errors.get(id);
          check(state, status);
          const values = new Float64Array(state.memory.buffer, out, 4);
          return { samples, mean: values[0], stdDev: values[1], low: values[2], high: values[3] };
        }));
      } finally {
        callbacks.delete(id);
        errors.delete(id);
      }
    },
    /** @param {number} nominal @param {number} stdDev @returns {UncertainValue} */
    create(nominal, stdDev) { return call(state, 'new', [nominal, stdDev]); },
<<<<<<< HEAD
    /** A bigint goes in exactly or is refused (status 33, inexact_integer), for example 2n ** 53n + 1n.
     * @param {number | bigint} value @returns {UncertainValue} */
    exact(value) {
      if (typeof value !== 'bigint') return call(state, 'exact', [value]);
      if (BigInt.asIntN(64, value) !== value) throw new UncertainError(33, 'inexact_integer');
      return call(state, 'exact_i64', [/** @type {any} */ (value)]);
    },
=======
    /** Read text as a value and its uncertainty, without creating an owned handle.
     * @param {string} text @param {{ impliedLastDigit?: boolean }} [options]
     * @returns {{ value: number, uncertainty: number }} */
    parse(text, options = {}) {
      if (typeof text !== 'string') throw new TypeError('Expected text');
      if (options.impliedLastDigit !== undefined && typeof options.impliedLastDigit !== 'boolean') {
        throw new TypeError('Expected a boolean impliedLastDigit');
      }
      const bytes = new TextEncoder().encode(text);
      return area(state, bytes.length, (input) => area(state, 24, (out) => {
        new Uint8Array(state.memory.buffer, input, bytes.length).set(bytes);
        const status = state.rm_uncertain_parse(input, bytes.length, Number(options.impliedLastDigit ?? false),
          out, out + 8, out + 16, out + 20);
        if (status === 21) {
          const view = new DataView(state.memory.buffer);
          const error = new UncertainError(status, 'parse_error');
          error.kind = view.getInt32(out + 16, true);
          error.position = view.getUint32(out + 20, true);
          throw error;
        }
        check(state, status);
        const view = new DataView(state.memory.buffer);
        return { value: view.getFloat64(out, true), uncertainty: view.getFloat64(out + 8, true) };
      }));
    },
    /** @param {number} value @returns {UncertainValue} */
    exact(value) { return call(state, 'exact', [value]); },
>>>>>>> d6148d680c20721a7447bccfd7cebc502a799a21
    /** @param {number[]} nominals @param {number[][]} covariance @returns {UncertainValue[]} */
    correlatedValues(nominals, covariance) {
      const n = nominals.length;
      if (covariance.length !== n || covariance.some((row) => !Array.isArray(row) || row.length !== n)) {
        check(state, STATUS.DIMENSION_MISMATCH);
      }
      return area(state, n * 8, (inputs) => area(state, n * n * 8, (matrix) => area(state, n * 4, (out) => {
        for (let i = 0; i < n; i++) {
          new DataView(state.memory.buffer).setFloat64(inputs + i * 8, nominals[i], true);
          for (let j = 0; j < n; j++) new DataView(state.memory.buffer).setFloat64(matrix + (i * n + j) * 8, covariance[i][j], true);
        }
        check(state, state.rm_uncertain_correlated_values(inputs, matrix, n, out));
        return Array.from({ length: n }, (_, i) => /** @type {UncertainValue} */ (new Uncertain(state, new DataView(state.memory.buffer).getUint32(out + i * 4, true))));
      })));
    },
    /** Derivative d value / d input; the input must be one independent input, else status 10.
     * @param {PublicUncertain} value @param {PublicUncertain} input @returns {number} */
    derivative(value, input) { return call(state, 'derivative', [handle(state, value), handle(state, input)], false); },
    /** Inverse-variance weighted mean; u_external = u_internal * Birge ratio.
     * @param {number[]} values @param {number[]} u @returns {import('./uncertain.d.ts').CombineResult} */
    weightedMean(values, u) { return combinePlain(state, 'weighted_mean', values, u); },
    /** Like weightedMean, with u_external = u_internal * max(1, Birge ratio).
     * @param {number[]} values @param {number[]} u @returns {import('./uncertain.d.ts').CombineResult} */
    weightedMeanScaled(values, u) { return combinePlain(state, 'weighted_mean_scaled', values, u); },
    /** Weighted mean of correlated measurements; covariance is n rows of n numbers.
     * @param {number[]} values @param {number[][]} covariance
     * @returns {import('./uncertain.d.ts').CombineResult} */
    weightedMeanCorrelated(values, covariance) {
      const n = values.length;
      if (covariance.length !== n || covariance.some((row) => !Array.isArray(row) || row.length !== n)) {
        check(state, STATUS.DIMENSION_MISMATCH);
      }
      const workLength = n * n + 2 * n;
      return withArrays(state, [values, covariance.flat(), new Array(workLength).fill(0)], ([pv, pc, pw]) =>
        area(state, 48, (out) => {
          check(state, state.rm_uncertain_weighted_mean_correlated(pv, pc, n, pw, workLength, out));
          return readCombine(state, out);
        }));
    },
    /** Weights w_i / sum w of the plain weighted mean; they add up to 1.
     * @param {number[]} u @returns {number[]} */
    weightsOfMean(u) {
      return withArrays(state, [u, new Array(u.length).fill(0)], ([pu, pw]) => {
        check(state, state.rm_uncertain_weights_of_mean(pu, u.length, pw));
        return Array.from(new Float64Array(state.memory.buffer, pw, u.length));
      });
    },
    /** True when a and b agree within k standard deviations of their difference.
     * @param {number} a @param {number} uA @param {number} b @param {number} uB
     * @param {number} correlation @param {number} k @returns {boolean} */
    agreesWithin(a, uA, b, uB, correlation, k) {
      return area(state, 8, (out) => {
        check(state, state.rm_uncertain_agrees_within(a, uA, b, uB, correlation, k, out));
        return new DataView(state.memory.buffer).getInt32(out, true) !== 0;
      });
    },
    /** Weighted mean of values of the module that keeps shared sources; free the mean.
     * @param {PublicUncertain[]} values
     * @returns {{ mean: UncertainValue, stats: import('./uncertain.d.ts').CombineResult }} */
    weightedMeanOf(values) {
      const handles = Array.from(values, (value) => handle(state, value)), n = handles.length;
      return area(state, Math.max(n, 1) * 4, (inputs) => area(state, 4, (outHandle) => area(state, 48, (stats) => {
        handles.forEach((value, i) => new DataView(state.memory.buffer).setUint32(inputs + i * 4, value, true));
        check(state, state.rm_uncertain_weighted_mean_of(inputs, n, outHandle, stats));
        const mean = /** @type {UncertainValue} */ (new Uncertain(state, new DataView(state.memory.buffer).getUint32(outHandle, true)));
        return { mean, stats: readCombine(state, stats) };
      })));
    },
    /** Every ratio a / b that agrees with the data. A limit that does not exist for the kind is null.
     * @param {number} a @param {number} uA @param {number} b @param {number} uB
     * @param {number} correlation @param {number} k
     * @returns {import('./uncertain.d.ts').RatioInterval} */
    ratioInterval(a, uA, b, uB, correlation, k) {
      return area(state, 40, (out) => {
        const status = state.rm_wasm_ratio_interval(a, uA, b, uB, correlation, k, out);
        if (status !== 0) throw new RatioError(status);
        const v = new Float64Array(state.memory.buffer, out, 5).slice();
        /** @param {number} x @returns {number | null} */
        const limit = (x) => (Number.isNaN(x) ? null : x);
        return { kind: ratioKinds[v[0] - 1], lower: limit(v[1]), upper: limit(v[2]), atMost: limit(v[3]), atLeast: limit(v[4]) };
      });
    },
    /** Ratio interval of two values of the module; the shared inputs set the correlation.
     * @this {UncertainModule}
     * @param {PublicUncertain} a @param {PublicUncertain} b @param {number} k
     * @returns {import('./uncertain.d.ts').RatioInterval} */
    ratioIntervalOf(a, b, k) {
      return this.ratioInterval(a.nominal(), a.stdDev(), b.nominal(), b.stdDev(), this.correlation(a, b), k);
    },
    /** @param {PublicUncertain} a @param {PublicUncertain} b @returns {number} */
    covariance(a, b) { return call(state, 'covariance', [handle(state, a), handle(state, b)], false); },
    /** @param {PublicUncertain} a @param {PublicUncertain} b @returns {number} */
    correlation(a, b) { return call(state, 'correlation', [handle(state, a), handle(state, b)], false); },
    /** @param {PublicUncertain[]} values @returns {number[][]} */
    covarianceMatrix(values) {
      const handles = Array.from(values, (value) => handle(state, value)), n = handles.length;
      return area(state, n * 4, (inputs) => area(state, n * n * 8, (out) => {
        handles.forEach((value, i) => new DataView(state.memory.buffer).setUint32(inputs + i * 4, value, true));
        check(state, state.rm_uncertain_covariance_matrix(inputs, n, out));
        return Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => new DataView(state.memory.buffer).getFloat64(out + (i * n + j) * 8, true)));
      }));
    },
    /** Weighted straight line y = a + b x.
     * @param {number[]} x @param {number[]} y @param {number[]} sy
     * @param {{ scaleByReducedChi2?: boolean }} [options]
     * @returns {import('./uncertain.d.ts').FitResult} */
    fitLineWeighted(x, y, sy, options = {}) {
      const scale = options.scaleByReducedChi2 ? 1 : 0, n = x.length;
      sameLength(n, y, sy);
      return fitCall(state, 'fit_line_weighted', [x, y, sy], ([px, py, ps], out) => {
        return state.rm_wasm_fit_line_weighted(px, py, ps, n, scale, out);
      }, 2);
    },
    /** Straight line with standard deviations in x and y; rho is the optional correlation per point.
     * @param {number[]} x @param {number[]} y @param {number[]} sx @param {number[]} sy
     * @param {{ rho?: number[], scaleByReducedChi2?: boolean }} [options]
     * @returns {import('./uncertain.d.ts').FitResult} */
    fitLineYork(x, y, sx, sy, options = {}) {
      const scale = options.scaleByReducedChi2 ? 1 : 0, n = x.length;
      sameLength(n, y, sx, sy, options.rho);
      return fitCall(state, 'fit_line_york', [x, y, sx, sy, options.rho ?? null], ([px, py, pa, ps, pr], out) => {
        return state.rm_wasm_fit_line_york(px, py, pa, ps, pr, n, scale, out);
      }, 2);
    },
    /** Polynomial fit; the parameters run from the constant term.
     * @param {number[]} x @param {number[]} y @param {number[]} sy @param {number} degree
     * @param {{ scaleByReducedChi2?: boolean }} [options]
     * @returns {import('./uncertain.d.ts').FitResult} */
    fitPolynomial(x, y, sy, degree, options = {}) {
      if (!Number.isInteger(degree) || degree < 0 || degree > 0xffff) throw new RangeError('Degree must be a small non-negative integer');
      const scale = options.scaleByReducedChi2 ? 1 : 0, n = x.length;
      sameLength(n, y, sy);
      return fitCall(state, 'fit_polynomial', [x, y, sy], ([px, py, ps], out) => {
        return state.rm_wasm_fit_polynomial(px, py, ps, n, degree, scale, out);
      }, degree + 1);
    },
    /** Linear model y = design * params; design is a list of rows of equal length.
     * @param {number[][]} design @param {number[]} y @param {number[]} sy
     * @param {{ scaleByReducedChi2?: boolean }} [options]
     * @returns {import('./uncertain.d.ts').FitResult} */
    fitLinearModel(design, y, sy, options = {}) {
      const scale = options.scaleByReducedChi2 ? 1 : 0, p = design[0]?.length ?? 0;
      if (p === 0 || design.some((row) => row.length !== p)) throw new FitError(2);
      sameLength(design.length, y, sy);
      return fitCall(state, 'fit_linear_model', [flat(design), y, sy], ([pd, py, ps], out) => {
        return state.rm_wasm_fit_linear_model(pd, p, py, ps, y.length, scale, out);
      }, p);
    },
    /** Generalised least squares with the covariance matrix of y (a list of rows).
     * @param {number[][]} design @param {number[]} y @param {number[][]} covY
     * @param {{ scaleByReducedChi2?: boolean }} [options]
     * @returns {import('./uncertain.d.ts').FitResult} */
    fitGls(design, y, covY, options = {}) {
      const scale = options.scaleByReducedChi2 ? 1 : 0, p = design[0]?.length ?? 0;
      if (p === 0 || design.some((row) => row.length !== p)) throw new FitError(2);
      sameLength(design.length, y);
      if (covY.length !== y.length || covY.some((row) => row.length !== y.length)) throw new FitError(2);
      return fitCall(state, 'fit_gls', [flat(design), y, flat(covY)], ([pd, py, pc], out) => {
        return state.rm_wasm_fit_gls(pd, p, py, pc, y.length, scale, out);
      }, p);
    },
    /** BCES line fit with errors in both variables; `line` is y_on_x (default), x_on_y, bisector or orthogonal.
     * @param {number[]} x @param {number[]} y @param {number[]} sx @param {number[]} sy
     * @param {{ rho?: number[], line?: 'y_on_x' | 'x_on_y' | 'bisector' | 'orthogonal' }} [options]
     * @returns {import('./uncertain.d.ts').BcesResult} */
    fitLineBces(x, y, sx, sy, options = {}) {
      const n = x.length, line = bcesLines[options.line ?? 'y_on_x'];
      if (line === undefined) throw new FitError(4);
      sameLength(n, y, sx, sy, options.rho);
      const v = rawCall(state, [x, y, sx, sy, options.rho ?? null], 9, ([px, py, pa, ps, pr], out) => {
        return state.rm_wasm_fit_line_bces(px, py, pa, ps, pr, n, line, out);
      });
      return { ...lineParams(v), meanX: v[6], meanY: v[7], intrinsicVariance: v[8] };
    },
    /** Chi squared of the line a + b x with intrinsic scatter eps.
     * @param {number[]} x @param {number[]} y @param {number[]} sx @param {number[]} sy
     * @param {number[]} params @param {number} eps @param {{ rho?: number[] }} [options]
     * @returns {number} */
    lineChi2(x, y, sx, sy, params, eps, options = {}) {
      const n = x.length;
      sameLength(n, y, sx, sy, options.rho);
      if (params.length !== 2) throw new FitError(2);
      return /** @type {number} */ (rawCall(state, [x, y, sx, sy, options.rho ?? null], 1, ([px, py, pa, ps, pr], out) => {
        return state.rm_wasm_line_chi2(px, py, pa, ps, pr, n, params[0], params[1], eps, out);
      })[0]);
    },
    /** Natural logarithm of the likelihood of the line a + b x with intrinsic scatter eps.
     * @param {number[]} x @param {number[]} y @param {number[]} sx @param {number[]} sy
     * @param {number[]} params @param {number} eps @param {{ rho?: number[] }} [options]
     * @returns {number} */
    lineLnLikelihood(x, y, sx, sy, params, eps, options = {}) {
      const n = x.length;
      sameLength(n, y, sx, sy, options.rho);
      if (params.length !== 2) throw new FitError(2);
      return /** @type {number} */ (rawCall(state, [x, y, sx, sy, options.rho ?? null], 1, ([px, py, pa, ps, pr], out) => {
        return state.rm_wasm_line_ln_likelihood(px, py, pa, ps, pr, n, params[0], params[1], eps, out);
      })[0]);
    },
    /** Intrinsic scatter in y for a reduced chi squared of 1 (the target is n - 2 unless given).
     * @param {number[]} x @param {number[]} y @param {number[]} sx @param {number[]} sy
     * @param {{ rho?: number[], targetChi2?: number }} [options]
     * @returns {import('./uncertain.d.ts').ScatterResult} */
    fitLineScatter(x, y, sx, sy, options = {}) {
      const n = x.length;
      sameLength(n, y, sx, sy, options.rho);
      const target = options.targetChi2;
      const v = rawCall(state, [x, y, sx, sy, options.rho ?? null], 9, ([px, py, pa, ps, pr], out) => {
        return target === undefined
          ? state.rm_wasm_fit_line_scatter(px, py, pa, ps, pr, n, out)
          : state.rm_wasm_line_scatter_at_chi2(px, py, pa, ps, pr, n, target, out);
      });
      return { ...lineParams(v), intrinsicSd: v[6], chi2: v[7], dof: v[8] };
    },
    /** Maximum-likelihood line with intrinsic scatter; needs 4 or more points.
     * @param {number[]} x @param {number[]} y @param {number[]} sx @param {number[]} sy
     * @param {{ rho?: number[] }} [options]
     * @returns {import('./uncertain.d.ts').ScatterMlResult} */
    fitLineScatterMl(x, y, sx, sy, options = {}) {
      const n = x.length;
      sameLength(n, y, sx, sy, options.rho);
      const v = rawCall(state, [x, y, sx, sy, options.rho ?? null], 10, ([px, py, pa, ps, pr], out) => {
        return state.rm_wasm_fit_line_scatter_ml(px, py, pa, ps, pr, n, out);
      });
      return {
        ...lineParams(v), intrinsicSd: v[6], intrinsicVariance: v[7],
        intrinsicVarianceSd: Number.isNaN(v[8]) ? null : v[8], lnLikelihood: v[9],
      };
    },
    /** Bayesian line fit with errors in x and y and upper limits in y (Gibbs sampler).
     * @param {number[]} x @param {number[]} y @param {number[]} sx @param {number[]} sy
     * @param {import('./uncertain.d.ts').BayesOptions} [options]
     * @returns {import('./uncertain.d.ts').BayesResult} */
    fitLineBayes(x, y, sx, sy, options = {}) {
      const n = x.length, samples = options.samples ?? 20000;
      sameLength(n, y, sx, sy, options.rho);
      sameLength(n, options.upperLimit?.map(Number));
      const upper = options.upperLimit ? options.upperLimit.map(Number) : null;
      return withArrays(state, [x, y, sx, sy, options.rho ?? null, upper], ([px, py, pa, ps, pr, pu]) => {
        const chainLength = options.chain ? samples * 3 : 0;
        return area(state, Math.max(chainLength, 1) * 8, (chain) => area(state, 72, (out) => {
          const status = state.rm_wasm_fit_line_bayes(px, py, pa, ps, pr, pu, n, options.components ?? 3,
            options.burnIn ?? 5000, samples, options.thin ?? 1, BigInt(options.seed ?? 0),
            options.chain ? chain : 0, out);
          if (status !== 0) throw new FitError(status);
          const v = new Float64Array(state.memory.buffer, out, 9).slice();
          const rows = options.chain ? new Float64Array(state.memory.buffer, chain, chainLength).slice() : null;
          return {
            ...lineParams(v), scatterMean: v[6], scatterSd: v[7], samples: v[8],
            chain: rows === null ? null : Array.from({ length: samples }, (_, i) => Array.from(rows.subarray(3 * i, 3 * i + 3))),
          };
        }));
      });
    },
    /** Value and standard deviation of a + b x for a fitted line.
     * @param {number[]} params @param {number[][]} cov @param {number} x
     * @returns {{ value: number, stdDev: number }} */
    linePredict(params, cov, x) {
      if (params.length !== 2 || cov.length !== 2 || cov.some((row) => row.length !== 2)) throw new FitError(2);
      return withArrays(state, [params, flat(cov)], ([pp, pc]) => area(state, 16, (out) => {
        const status = state.rm_wasm_line_predict(pp, pc, x, out);
        if (status !== 0) throw new FitError(status);
        const v = new Float64Array(state.memory.buffer, out, 2);
        return { value: v[0], stdDev: v[1] };
      }));
    },
    /** Fitted parameters and covariance rows as correlated uncertain values; free each one.
     * @this {UncertainModule}
     * @param {number[]} params @param {number[][]} cov @returns {UncertainValue[]} */
    fitParameters(params, cov) { return /** @type {UncertainValue[]} */ (/** @type {unknown} */ (this.correlatedValues(params, cov))); },
    /** @param {number} status @returns {string} */
    statusName(status) { return stringAt(state, state.rm_uncertain_status_name(status) >>> 0); },
    /** @returns {string} */
    version() { return stringAt(state, state.rm_uncertain_version() >>> 0); },
  };
}
