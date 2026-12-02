/** @typedef {import('./uncertain.d.ts').UncertainModule} UncertainModule */
const stateKey = Symbol('module');
const handleKey = Symbol('handle');
export const STATUS = Object.freeze({
  OK: 0, INVALID_STD_DEV: 1, DIMENSION_MISMATCH: 2, NON_FINITE_COVARIANCE: 3,
  NOT_SYMMETRIC: 4, NULL_POINTER: 5, PANIC: 6, UNKNOWN_ERROR: 7,
  NOT_POSITIVE_SEMIDEFINITE: 8, VAR_ID_EXHAUSTED: 9, NOT_AN_INPUT: 10,
});
export class UncertainError extends Error {
  constructor(status, statusName) {
    super(`${statusName} (status ${status})`);
    this.name = 'UncertainError';
    this.status = status;
    this.statusName = statusName;
  }
}
function stringAt(state, pointer) {
  let text = '';
  for (let byte; (byte = new DataView(state.memory.buffer).getUint8(pointer++)) !== 0;) {
    text += String.fromCharCode(byte);
  }
  return text;
}
function check(state, status) {
  if (status !== STATUS.OK) {
    throw new UncertainError(status, stringAt(state, state.rm_uncertain_status_name(status) >>> 0));
  }
}
function area(state, bytes, use) {
  const size = Math.max(bytes, 8);
  if (!Number.isSafeInteger(size) || size > 0xffffffff) check(state, STATUS.DIMENSION_MISMATCH);
  const pointer = state.rm_wasm_alloc(size) >>> 0;
  if (!pointer) check(state, STATUS.NULL_POINTER);
  try { return use(pointer); } finally { state.rm_wasm_free(pointer, size); }
}
function handle(state, value) {
  if (!(value instanceof Uncertain) || value[stateKey] !== state) {
    throw new TypeError('Expected an Uncertain from the same module');
  }
  return value[handleKey];
}
function call(state, name, args, owned = true) {
  return area(state, 8, (out) => {
    check(state, state[`rm_uncertain_${name}`](...args, out));
    return owned ? new Uncertain(state, new DataView(state.memory.buffer).getUint32(out, true))
      : new DataView(state.memory.buffer).getFloat64(out, true);
  });
}
/** An owned value; free every result explicitly. State and handle are internal.
 * @param {WebAssembly.Exports} state @param {number} pointer
 */
export class Uncertain {
  constructor(state, pointer) { this[stateKey] = state; this[handleKey] = pointer; }
  /** @returns {void} */
  free() {
    if (this[handleKey] !== 0) this[stateKey].rm_uncertain_free(this[handleKey]);
    this[handleKey] = 0;
  }
}
const unary = {
  clone: 'clone', neg: 'neg', exp: 'exp', exp2: 'exp2', expM1: 'exp_m1',
  ln: 'ln', ln1p: 'ln_1p', log10: 'log10', log2: 'log2', sqrt: 'sqrt', cbrt: 'cbrt',
  sin: 'sin', cos: 'cos', tan: 'tan', asin: 'asin', acos: 'acos', atan: 'atan',
  sinh: 'sinh', cosh: 'cosh', tanh: 'tanh', asinh: 'asinh', acosh: 'acosh',
  atanh: 'atanh', abs: 'abs', erf: 'erf', erfc: 'erfc', gamma: 'gamma',
};
for (const [js, c] of Object.entries(unary)) {
  /** @returns {Uncertain} */
  Uncertain.prototype[js] = function () { return call(this[stateKey], c, [this[handleKey]]); };
}
for (const [js, c] of Object.entries({ nominal: 'nominal', stdDev: 'std_dev', variance: 'variance' })) {
  /** @returns {number} */
  Uncertain.prototype[js] = function () { return call(this[stateKey], c, [this[handleKey]], false); };
}
for (const name of ['add', 'sub', 'mul', 'div', 'pow', 'atan2', 'hypot']) {
  /** @param {Uncertain} b @returns {Uncertain} */
  Uncertain.prototype[name] = function (b) { return call(this[stateKey], name, [this[handleKey], handle(this[stateKey], b)]); };
}
for (const name of ['log', 'powf', 'powi']) {
  /** @param {number} argument @returns {Uncertain} */
  Uncertain.prototype[name] = function (argument) {
    if (name === 'powi' && (!Number.isInteger(argument) || argument < -2147483648 || argument > 2147483647)) {
      throw new RangeError('Exponent must be an i32 integer');
    }
    return call(this[stateKey], name, [this[handleKey], argument]);
  };
}
/** Instantiate an independent module with a host callback table.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} source
 * @returns {Promise<UncertainModule>}
 */
export async function load(source) {
  const callbacks = new Map(), errors = new Map();
  let nextCallback = 1;
  const rm_wasm_host_call = (id, ptr, n) => {
    id >>>= 0;
    if (errors.has(id)) return NaN;
    try {
      const values = new Float64Array(state.memory.buffer, ptr >>> 0, n >>> 0).slice();
      return Number(callbacks.get(id)(values));
    } catch (error) {
      errors.set(id, error);
      return NaN;
    }
  };
  const result = await WebAssembly.instantiate(source, { env: { rm_wasm_host_call } });
  const state = (result instanceof WebAssembly.Instance ? result : result.instance).exports;
  return {
    /** Portable scalar math for callbacks that need bit equality with Rust.
     * @type {import('./uncertain.d.ts').LibmFunctions} */
    libm: Object.freeze({
      exp: (x) => state.rm_wasm_libm_exp(x), ln: (x) => state.rm_wasm_libm_ln(x),
      sin: (x) => state.rm_wasm_libm_sin(x), cos: (x) => state.rm_wasm_libm_cos(x),
    }),
    /** Propagate normal inputs through a synchronous callback; rethrow its first error.
     * @param {Uncertain[]} inputs @param {(x: Float64Array) => number} f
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
    /** @param {number} nominal @param {number} stdDev @returns {Uncertain} */
    create(nominal, stdDev) { return call(state, 'new', [nominal, stdDev]); },
    /** @param {number} value @returns {Uncertain} */
    exact(value) { return call(state, 'exact', [value]); },
    /** @param {number[]} nominals @param {number[][]} covariance @returns {Uncertain[]} */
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
        return Array.from({ length: n }, (_, i) => new Uncertain(state, new DataView(state.memory.buffer).getUint32(out + i * 4, true)));
      })));
    },
    /** @param {Uncertain} a @param {Uncertain} b @returns {number} */
    covariance(a, b) { return call(state, 'covariance', [handle(state, a), handle(state, b)], false); },
    /** @param {Uncertain} a @param {Uncertain} b @returns {number} */
    correlation(a, b) { return call(state, 'correlation', [handle(state, a), handle(state, b)], false); },
    /** @param {Uncertain[]} values @returns {number[][]} */
    covarianceMatrix(values) {
      const handles = Array.from(values, (value) => handle(state, value)), n = handles.length;
      return area(state, n * 4, (inputs) => area(state, n * n * 8, (out) => {
        handles.forEach((value, i) => new DataView(state.memory.buffer).setUint32(inputs + i * 4, value, true));
        check(state, state.rm_uncertain_covariance_matrix(inputs, n, out));
        return Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => new DataView(state.memory.buffer).getFloat64(out + (i * n + j) * 8, true)));
      }));
    },
    /** @param {number} status @returns {string} */
    statusName(status) { return stringAt(state, state.rm_uncertain_status_name(status) >>> 0); },
    /** @returns {string} */
    version() { return stringAt(state, state.rm_uncertain_version() >>> 0); },
  };
}
