# @ricemath/uncertain

This package calculates numbers with linear uncertainty propagation.
Every number comes from the packaged `.wasm` file, which is the ricemath-uncertain Rust core compiled to WebAssembly.
The JavaScript wrapper computes nothing itself.

## Install

```sh
npm install @ricemath/uncertain
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load } from '@ricemath/uncertain';

const api = await load();
const format = (v) => String(Number(v.toPrecision(15)));
const [x, y] = api.correlatedValues([3.0, 2.0], [[0.16, 0.06], [0.06, 0.09]]);
const product = x.mul(y);
const ratio = x.div(y);
console.log(format(product.nominal()), format(product.stdDev()));
// 6 1.47309198626562
console.log(format(ratio.nominal()), format(ratio.stdDev()));
// 1.5 0.213600093632938
for (const value of [ratio, product, y, x]) value.free();
```

Every result is an owned value. Call `free()` on it when you no longer need it.

## Example (browser)

Call `load()` with no argument. It fetches `ricemath_uncertain_wasm.wasm` from the folder of `uncertain.js`.
A bundler can move the `.wasm` file. In that case, pass the bytes or a compiled module:

```js
import { load } from '@ricemath/uncertain';

const bytes = await (await fetch('/assets/ricemath_uncertain_wasm.wasm')).arrayBuffer();
const api = await load(bytes);
// or: const api = await load(await WebAssembly.compileStreaming(fetch(url)));
```

Each load creates an independent instance. One instance runs one call at a time.

## Functions

| Function | Description |
|---|---|
| `load(source?)` | Load the module. The optional source is bytes or a `WebAssembly.Module`. |
| `api.create(nominal, stdDev)` | Make an independent input. |
| `api.exact(value)` | Make a value with no uncertainty. |
| `api.correlatedValues(nominals, covariance)` | Make correlated inputs from a covariance matrix. |
| `api.covariance(a, b)`, `api.correlation(a, b)` | Covariance and correlation of two values. |
| `api.covarianceMatrix(values)` | Covariance matrix of a list of values. |
| `api.monteCarlo(inputs, f, samples, seed)` | Seeded Monte Carlo run. It returns `{ samples, mean, stdDev, low, high }`. |
| `api.libm` | `exp`, `ln`, `sin` and `cos` from the module, with the same bits as the Rust core. |
| `api.statusName(status)`, `api.version()` | Name of a status code; version string. |
| `nominal()`, `stdDev()`, `variance()` | Read a value. |
| `clone()`, `free()` | Copy a value (it keeps its correlations); release a value. |
| `neg`, `add`, `sub`, `mul`, `div`, `pow`, `atan2`, `hypot` | Arithmetic and two-value functions. |
| `log(base)`, `powf(exponent)`, `powi(exponent)` | Functions with a number argument. |
| `exp`, `exp2`, `expM1`, `ln`, `ln1p`, `log10`, `log2`, `sqrt`, `cbrt`, `abs` | Exponential, logarithm and root functions. |
| `sin`, `cos`, `tan`, `asin`, `acos`, `atan` | Trigonometric functions. |
| `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh` | Hyperbolic functions. |
| `erf`, `erfc`, `gamma` | Special functions. |

## Errors

A failed call throws `UncertainError`. It has a numeric `status` and a string `statusName`.
`STATUS` is a frozen object of the codes:

| Constant | Value | `statusName` |
|---|---:|---|
| `OK` | 0 | `ok` |
| `INVALID_STD_DEV` | 1 | `invalid_std_dev` |
| `DIMENSION_MISMATCH` | 2 | `dimension_mismatch` |
| `NON_FINITE_COVARIANCE` | 3 | `non_finite_covariance` |
| `NOT_SYMMETRIC` | 4 | `not_symmetric` |
| `NULL_POINTER` | 5 | `null_pointer` |
| `PANIC` | 6 | `panic` |
| `UNKNOWN_ERROR` | 7 | `unknown_error` |
| `NOT_POSITIVE_SEMIDEFINITE` | 8 | `not_positive_semidefinite` |
| `VAR_ID_EXHAUSTED` | 9 | `var_id_exhausted` |
| `NOT_AN_INPUT` | 10 | see `api.statusName(10)` |

Argument checks can also throw `TypeError` or `RangeError`.
A Rust panic is a WebAssembly trap. Load the module again after a trap.

## Numbers and accuracy

All numbers are IEEE 754 binary64 (`number`). The seed of `monteCarlo` is a number or a bigint.
Floating-point domain errors can return NaN or infinity with a success status.
A callback that uses only `+`, `-`, `*` and `/` gives the same bits in JavaScript and Rust when the operation order matches.
For `exp`, `ln`, `sin` and `cos` in a callback, use `api.libm`. JavaScript `Math` functions do not promise the same bits.
The repository replays every case of its oracle files under Node and compares the bits with the Rust core.

## Documentation

Read the full document at https://github.com/ricemath/ricemath-uncertain/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.
