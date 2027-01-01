// D5.7 probe: triggers each status the wasm module can return; prints `OK <code> <name>`.
import { load, UncertainError, STATUS } from './wasm/js/uncertain.js';
import { readFileSync } from 'node:fs';

const api = await load(readFileSync(process.argv[1]));
const a = api.create(1, 1);
const b = api.exact(2);
const probes = [
  [STATUS.INVALID_STD_DEV, () => api.create(1, -1)],
  [STATUS.DIMENSION_MISMATCH, () => api.correlatedValues([1, 2], [[1]])],
  [STATUS.NON_FINITE_COVARIANCE, () => api.correlatedValues([1], [[Infinity]])],
  [STATUS.NOT_SYMMETRIC, () => api.correlatedValues([1, 2], [[1, 0.5], [0.1, 1]])],
  [STATUS.NOT_POSITIVE_SEMIDEFINITE, () => api.correlatedValues([1, 2], [[1, 2], [2, 1]])],
  [STATUS.INEXACT_INTEGER, () => api.exact(2n ** 53n + 1n)],
  // The JavaScript API has no `derivative`, so call the raw export of the module for code 10.
  [STATUS.NOT_AN_INPUT, () => {
    const [stateKey, handleKey] = Object.getOwnPropertySymbols(a);
    const raw = a[stateKey];
    const out = raw.rm_wasm_alloc(8);
    const code = raw.rm_uncertain_derivative(a[handleKey], b[handleKey], out);
    raw.rm_wasm_free(out, 8);
    throw new UncertainError(code, api.statusName(code));
  }],
];
for (const [code, f] of probes) {
  try {
    f();
    console.log('NOERR', code);
  } catch (e) {
    if (!(e instanceof UncertainError)) {
      console.log('OTHER', code, e.message);
    } else {
      const good = e.status === code && e.statusName === api.statusName(code);
      console.log(good ? 'OK' : 'BAD', code, e.statusName);
    }
  }
}
