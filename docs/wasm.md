# WebAssembly and JavaScript

The module is the C library compiled for `wasm32-unknown-unknown`, with no
formula of its own. All calculations use the Rust core. It uses a plain C ABI,
without wasm-bindgen.

## Install from npm

```sh
npm install @ricemath/uncertain
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/uncertain.
The package is an ES module and contains the `.wasm` file.

To build from source, read the next section.

## Build

From the repository root:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-uncertain-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm`.
The build needs the Rust target `wasm32-unknown-unknown` installed.

## Load

In Node, import the wrapper and read the compiled module:

```js
import { load } from './wasm/js/uncertain.js';
import { readFileSync } from 'node:fs';

const path = 'target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm';
const api = await load(readFileSync(path));
```

In a browser, serve the wrapper and module and load the bytes:

```js
import { load } from './wasm/js/uncertain.js';

const url = './ricemath_uncertain_wasm.wasm';
const api = await load(await (await fetch(url)).arrayBuffer());
```

`load` also accepts a compiled `WebAssembly.Module`. Each load creates an
independent instance. The gate tests Node; it does not test a browser.
One instance runs one call at a time, with no threads.

## npm package

`wasm/js/` is the npm package `@ricemath/uncertain` (Node 22 or later). The script
`wasm/build-npm.sh` builds the release module and copies it, as
`ricemath_uncertain_wasm.wasm`, with `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` into
`wasm/js/`; these copies are git-ignored. `load()` with no argument loads that packaged
module next to `uncertain.js` (`readFile` in Node, `fetch` in a browser):

```js
import { load } from '@ricemath/uncertain';

const api = await load();
```

`node --test wasm/tests/package.mjs` packs the folder, installs the tarball offline into a
temporary folder and checks `load()` and `load(bytes)` against a recorded fixture result.
The workflow `.github/workflows/npm.yml` publishes on a tag `npm-v*` with npm trusted
publishing (OIDC, no token secret).

## Names, values and ownership

Wrapper names use camelCase after removing `rm_uncertain_`: `exp_m1` becomes
`expM1`, `ln_1p` becomes `ln1p`, `std_dev` becomes `stdDev`, and `new` becomes
`create`. For example, `api.create(nominal, stdDev)` makes an independent input,
and `api.correlatedValues(nominals, covariance)` makes correlated inputs from a
nested, row-major covariance matrix. Methods such as `x.mul(y)` and `x.sin()`
return new values. `nominal()`, `stdDev()` and `variance()` return numbers;
`api.covariance`, `api.correlation` and `api.covarianceMatrix` inspect values.

Call `free()` on every input, clone and result, preferably in a `finally` block:
JavaScript has no destructor that runs at a known time. Do not use a freed
value. A clone keeps the original correlations; a new independent input does
not. Pass values from the same loaded instance to a call. Monte Carlo returns
plain numbers, which do not need freeing.

## Errors and traps

Import `UncertainError` and `STATUS` from `wasm/js/uncertain.js`. Status errors
throw `UncertainError`, with numeric `status` and string `statusName` members.
`STATUS` is a frozen object of named codes (`OK`, `INVALID_STD_DEV`, and so on);
`api.statusName(code)` returns the C status name. The status table in
[the C library document](c-api.md#status-codes) lists the codes and meanings.
The constants below are members of `STATUS`:

| Constant | Value | `statusName` | Meaning |
|---|---:|---|---|
| `OK` | 0 | `ok` | Success |
| `INVALID_STD_DEV` | 1 | `invalid_std_dev` | Negative or NaN standard deviation |
| `DIMENSION_MISMATCH` | 2 | `dimension_mismatch` | Covariance dimensions differ or are too large |
| `NON_FINITE_COVARIANCE` | 3 | `non_finite_covariance` | Nonfinite covariance entry |
| `NOT_SYMMETRIC` | 4 | `not_symmetric` | Asymmetric covariance matrix |
| `NULL_POINTER` | 5 | `null_pointer` | Null input or output pointer |
| `PANIC` | 6 | `panic` | Reserved here: a panic traps instead |
| `UNKNOWN_ERROR` | 7 | `unknown_error` | Unrecognized core error |
| `NOT_POSITIVE_SEMIDEFINITE` | 8 | `not_positive_semidefinite` | Indefinite covariance matrix |
| `VAR_ID_EXHAUSTED` | 9 | `var_id_exhausted` | Independent input identities exhausted |
| `NOT_AN_INPUT` | 10 | `not an input` | Value does not depend on exactly one independent input |
| `INEXACT_INTEGER` | 33 | `inexact_integer` | Whole number (`bigint`) is not exact in an `f64` |

For example, `api.create(1.0, -1.0)` throws status `STATUS.INVALID_STD_DEV`.
Argument checks can also throw JavaScript `TypeError` or `RangeError`.
Floating-point domain errors can return NaN or infinity with a success status.

Rust panics are WebAssembly traps: status 6 does not return. Load the module
again after a trap and create new values in that instance.

## Method and function list

Every name of `wasm/js/uncertain.d.ts` is listed here; `tools/wasm/check-dts.mjs`
and the test `d6_6_docs_name_every_c_and_wasm_function` diff it against the
wrapper and the C header.

- `api.version()` returns the library version string.
- `api.exact(value)` accepts a `number` or a `bigint`; a `bigint` calls
  `rm_uncertain_exact_i64` (there is no separate `exactI64` member) and throws
  `UncertainError` with status 33 (`STATUS.INEXACT_INTEGER`) when an `f64` cannot
  hold it without rounding, such as `2n ** 53n + 1n`.
- `api.parse(text, { impliedLastDigit: false })` reads a value and its uncertainty
  from text and returns `{ value, uncertainty }` as plain numbers. The options
  argument is optional. Set `impliedLastDigit` to `true` to infer uncertainty from
  the last digit when none is written. Invalid text throws `UncertainError` with
  status 21 (`parse_error`), an error `kind` and a UTF-8 byte `position`.
- Arithmetic methods: `neg`, `add`, `sub`, `mul`, `div`, `pow`, `powf`, `powi`,
  `atan2` and `hypot`.
- Unary methods: `abs`, `sqrt`, `cbrt`, `exp2`, `log2`, `log10`, `acos`, `asin`,
  `atan`, `acosh`, `asinh`, `atanh`, `sinh`, `cosh` and `tanh`, with the
  methods named in the sections above.
- `api.derivative(value, input)` returns the partial derivative of a result with respect
  to an independent input.
- Special functions are the methods `erf`, `erfc` and `gamma`.
- Weighted mean: `weightedMean`, `weightedMeanScaled`, `weightedMeanCorrelated`,
  `weightedMeanOf`, `weightsOfMean` and the test `agreesWithin`.

## Raw exports

Callers without the wrapper can instantiate the module with the host import
specified below. The raw exports are `memory`, `rm_wasm_alloc`, `rm_wasm_free`,
every `rm_uncertain_*` function of `capi/include/ricemath_uncertain.h`,
`rm_wasm_monte_carlo`, and `rm_wasm_libm_exp`, `rm_wasm_libm_ln`,
`rm_wasm_libm_sin` and `rm_wasm_libm_cos`.

The C functions keep their names, arguments and status codes. Pointers and
`size_t` are 32-bit offsets into `memory`; doubles occupy eight bytes. Follow
the header's ownership and pointer rules. `rm_wasm_alloc(size)` allocates a
buffer aligned to eight bytes and returns zero for zero size, invalid size or
allocation failure. Free each buffer with `rm_wasm_free(pointer, size)`, using
the original size. Reacquire memory views after calls that may grow memory.

`rm_wasm_monte_carlo(inputs, n, callback, samples, seed, out)` takes an array
of handle offsets and a registered host callback id. The seed is an unsigned
64-bit integer (a bigint at the raw JavaScript boundary). On success it writes
four doubles at `out`: mean, standard deviation, low and high quantiles.
The scalar `rm_wasm_libm_*` exports take and return a double.

## TypeScript declarations

`wasm/js/uncertain.d.ts` contains the hand-written declarations for the wrapper.
The gate runs `tools/wasm/check-dts.mjs` to check that the exported names and
method names agree with the wrapper. This is a name check, not a TypeScript
type check.

## Fits of data with uncertainties

The JavaScript wrapper has `fitLineWeighted`, `fitLineYork`, `fitPolynomial`, `fitLinearModel`, `fitGls`, `linePredict` and `fitParameters`. A fit returns `{ params, cov, chi2, dof, scale }`. The plain call scales nothing; pass `{ scaleByReducedChi2: true }` to multiply `cov` by chi-squared per degree of freedom. Invalid input throws `FitError`; its `statusName` names the cause, for example `invalid_uncertainty` for a zero uncertainty. Each function has a section with an example in the [npm page](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md).

## Ratio interval and exact fractions

`api.ratioInterval(a, uA, b, uB, correlation, k)` gives every ratio `a / b` that agrees with the data (the interval of Fieller). Use it instead of `r +/- u` when `uB / b` is about 5 % or more; `k = 1.96` gives about 95 %. `api.ratioIntervalOf(x, y, k)` does the same for two values of the module; the correlation comes from their shared inputs.

```js
const x = api.create(10, 0.5);
const i = api.ratioIntervalOf(x, x, 1.96); // kind 'Bounded', lower = upper = 1
```

The result is `{ kind, lower, upper, atMost, atLeast }`. Read `kind` first: `RATIO_KIND.Bounded`, `Outside`, `AtMost`, `AtLeast` or `Unlimited` (the strings of the Rust enum). A limit that does not exist for the kind is `null` in JavaScript, where the C library gives NaN; it is not a usable number. `Bounded` uses `lower` and `upper`. `Outside` uses `atMost` and `atLeast` (every ratio up to `atMost` or from `atLeast`), so it never looks like a bounded range. `Unlimited` has no limit. Invalid input throws `RatioError`; its `statusName` names the cause, for example `zero_denominator`.

JavaScript has no standard fraction type, so a fraction is one exact number over another,.

## Line fits with intrinsic scatter and upper limits

The module exports `rm_wasm_fit_line_bces`, `rm_wasm_line_chi2`, `rm_wasm_line_ln_likelihood`, `rm_wasm_fit_line_scatter`, `rm_wasm_line_scatter_at_chi2`, `rm_wasm_fit_line_scatter_ml` and `rm_wasm_fit_line_bayes` (Rust file `wasm/src/scatter.rs`). Each returns 0 or a fit status (1 to 9 as in the fit functions, 100 for a null pointer) and writes its numbers to an `out` buffer of doubles. A null `rho` or `upper` means none. `upper` holds one double per point; a value other than 0 marks an upper limit.

The JavaScript wrapper has `fitLineBces`, `lineChi2`, `lineLnLikelihood`, `fitLineScatter` (with `targetChi2` for `rm_wasm_line_scatter_at_chi2`), `fitLineScatterMl` and `fitLineBayes`. Every function has a section with an example in the [npm page](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md). The plain call of `fitLineScatter` is:

```js
const r = api.fitLineScatter([0, 1, 2, 3, 4], [0, 1.5, 1.5, 3.5, 3], [0, 0, 0, 0, 0], [0.1, 0.1, 0.1, 0.1, 0.1]);
console.log(r.params.map((p) => p.toFixed(3)).join(' '), r.intrinsicSd.toFixed(3), r.chi2.toFixed(3), r.dof);
```

```text
0.300 0.800 0.651 3.000 3
```

The example is in the npm page too; the test of that page runs it and checks the output. Invalid input throws `FitError`; `node --test wasm/tests/line_scatter.mjs` replays the reference files and checks one invalid input for each function. The Rust functions have no callback, so no error crosses the C call.


## Status

| Part | Content | Status |
|---|---|---|
| 1 | crate `wasm/`, exports of the C library, export check | done |
| 2 | JavaScript wrapper `wasm/js/` and `.d.ts` | done |
| 3 | replay of the oracle cases under Node, bit compare | done |
| 4 | Monte Carlo mode through one host import | done |
| 5 | full document, Node example, README | done |

## Proof by replay

`wasm/examples/core_results.rs` evaluates every expression in the two oracle case
files with the host Rust core and prints one JSON line per case. The gate pipes
these lines to `tools/wasm/replay.mjs`, which evaluates the same cases under Node
through `wasm/js/uncertain.js`. All case arithmetic and math run in WebAssembly.

The replay compares the nominal value, standard deviation, the full covariance
matrix of the result followed by the inputs in row order, and each covariance
between the result and an input. It compares hexadecimal f64 bits, including the
sign of zero; all NaNs are encoded as `nan` and count as equal. It also checks
case counts, unique file/id pairs and coverage of every operation in the C replay.
Every temporary and input value is freed.

A run printed:

```text
wasm replay: cases_arith.json 2048 cases, cases_math.json 2494 cases, 67238 values compared, 0 differences
```

## Callbacks and the Monte Carlo mode

The module imports exactly one host function:
`env.rm_wasm_host_call(callback: u32, x: u32, n: u32) -> f64`.
`x` is the memory offset of `n` doubles, valid during the call. The wrapper
keeps a table from callback ids to JavaScript functions and copies the doubles
into a new `Float64Array` before calling the function, so memory growth does not
invalidate the array. `monteCarlo(inputs, f, samples, seed)` registers `f`, runs
the core sampler and removes the callback in a `finally` block. It returns
`{ samples, mean, stdDev, low, high }`; seed accepts a number or bigint and is
reduced to an unsigned 64-bit integer.

If the callback throws, the host keeps the first thrown value, returns NaN and
skips further calls to that callback. After the core returns, the wrapper throws
the same value. Status errors throw `UncertainError`. Each call cleans its table
entry, so the next call can succeed after an error.

Callbacks that use only `+`, `-`, `*` and `/` on doubles give the same bits in
JavaScript and Rust when the operation order matches (IEEE 754 binary64, with
no fused operations). For exponential, natural logarithm, sine and cosine,
use the frozen `api.libm` member: `exp`, `ln`, `sin` and `cos` call the module's
scalar libm exports. JavaScript `Math` functions do not promise the same bits.
The replay checks linear arithmetic, exponential and sine-times callbacks
against the native Rust core, plus zero samples and callback error recovery.

## Example

`wasm/js/example.mjs` constructs correlated inputs, computes four results and
the correlation of the product and ratio, then demonstrates a status error.
It also runs a seeded Monte Carlo calculation of the product. Every owned
value is freed in a `finally` block. Run it from the repository root:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm
```

Numbers use `String(Number(v.toPrecision(15)))`; for these values this matches
C's `%.15g`. The gate compares all output with this block and its first six
lines with the C example in `docs/c-api.md`:

<!-- expected output of wasm/js/example.mjs -->
```text
x * y: 6 1.47309198626562
x / y: 1.5 0.213600093632938
x - x: 0 0
sin(x): 0.141120008059867 0.395996998640178
correlation: -0.13506960331637
status: 1 invalid_std_dev
monte carlo x * y: 6.05612911944034 1.48435331583371
```
