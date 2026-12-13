# ricemath-uncertain, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres. You then know how much paint or floor board to buy.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. In Excel, every function name starts with the namespace `UNCERTAIN`.

## Install

The Excel binding is in this repository. It is in no package registry. You build it from a checkout of the repository.

There are two ways to use it. Choose one. Load only one of them in a workbook.

- **Office add-in** (this page). It is a set of Office.js custom functions (functions that a web page gives to Excel). It runs in Excel on the web, on Mac and on Windows. It needs CustomFunctionsRuntime 1.1 and SharedRuntime 1.1, and a web server with HTTPS. Choose this one first.
- **XLL add-in** (a native file for Excel). It runs in 64-bit Excel for Windows desktop only. It needs no web server. It is faster for large sheets. It is not signed. The [XLL page](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel-xll.md) gives its install steps.

To install the Office add-in from a checkout, you need the Rust wasm target and Node:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-uncertain-wasm
node excel/tools/addin.mjs build target/excel/dist
```

Then:

1. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a certificate that Excel trusts.
2. In Excel, use Insert > Add-ins > Upload My Add-in. Select `target/excel/dist/excel/manifest.xml`.
3. Type a formula such as `=UNCERTAIN.ERF(x)` in a cell.

The add-in has no import line. Excel finds the functions by their names. The full build text is under [Technical notes](#technical-notes).

## Quick start

A worksheet cannot make an uncertain value today. The functions take uncertain objects that the add-in owns. The program in the [Example](#example) part makes two such inputs, `x` and `y`, and calls the functions as Excel does. Run it with `node --experimental-strip-types excel/examples/example.ts <module.wasm>`.

The inputs `x` and `y` have the nominals 1 and 2, the deviations 0.1 and 0.2, and the covariance 0.01. This program gets a result:

```text
=UNCERTAIN.ERF(x) | 0.84270079295 +/- 0.0415107497421
=UNCERTAIN.CORRELATION(x,y) | 0.5
```

A covariance of -1 is not allowed. This program shows the error, `#NUM!`:

```text
=UNCERTAIN.CORRELATED_VALUES({1},{-1}) | #NUM!: Input/value: not_positive_semidefinite
```

## Functions

Every function has the namespace `UNCERTAIN`. All numbers are double precision. Arguments `a`, `b` and `value` are uncertain objects that the add-in owns. Free every input and result when you finish. A call is the formula that a person types in a cell.

| Function | What it does |
|---|---|
| [`UNCERTAIN.COVARIANCE`](#covariance) | How much two values move together. |
| [`UNCERTAIN.CORRELATION`](#correlation) | How strongly two values move together, from -1 to 1. |
| [`UNCERTAIN.COVARIANCE_MATRIX`](#covariance_matrix) | How every pair in a list moves together. |
| [`UNCERTAIN.CORRELATED_VALUES`](#correlated_values) | Makes values that move together. |
| [`UNCERTAIN.ERF`](#erf) | The error function. |
| [`UNCERTAIN.ERFC`](#erfc) | The complementary error function. |
| [`UNCERTAIN.GAMMA`](#gamma) | The gamma function. |

### `COVARIANCE`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Call:** `=UNCERTAIN.COVARIANCE(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | uncertain value (an object of the add-in) | its own unit | First value. | Any value. |
| `b` | uncertain value (an object of the add-in) | its own unit | Second value. | Any value. |

**Result:** A number. Its unit is the unit of `a` times the unit of `b`. It is the covariance.

**Errors:** None from the add-in. A NaN input gives NaN.

**Example:**

```text
=UNCERTAIN.COVARIANCE(x,y) | 0.01
```

**Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### `CORRELATION`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Call:** `=UNCERTAIN.CORRELATION(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | uncertain value (an object of the add-in) | its own unit | First value. | Any value. |
| `b` | uncertain value (an object of the add-in) | its own unit | Second value. | Any value. The unit can differ from the unit of `a`. |

**Result:** A number from -1 to 1. It has no unit.

**Errors:** No cell error from the add-in. If one value has zero uncertainty, the result is NaN. Use values that have an uncertainty.

**Example:**

```text
=UNCERTAIN.CORRELATION(x,y) | 0.5
```

**Method:** It divides the covariance by the product of the two standard deviations.

### `COVARIANCE_MATRIX`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Call:** `=UNCERTAIN.COVARIANCE_MATRIX(values)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | list of uncertain values | each in its own unit | The values to compare. | The list can be empty. |

**Result:** A square table of numbers, one row for each value. Entry (i, j) has the unit of value i times the unit of value j. The diagonal holds variances (the standard deviation multiplied by itself).

**Errors:** None. The function does not fail, and it gives no cell error.

**Example:**

```text
=UNCERTAIN.COVARIANCE_MATRIX(x,y) | 0.01, 0.01 ; 0.01, 0.04
```

**Method:** It finds the covariance of each pair.

### `CORRELATED_VALUES`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Call:** `=UNCERTAIN.CORRELATED_VALUES(nominals, cov)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominals` | list of n numbers | the unit of each input | The best guesses. | Any number. |
| `cov` | n-by-n table of numbers | product of the units of the two inputs | Covariances (how two values change together). | Every entry is finite. The table is symmetric and positive semidefinite (no direction has a negative spread). A singular table is allowed. An empty input is allowed. |

**Result:** A list of n uncertain values, one for each nominal, in the unit of the nominal.

**Errors:** `#NUM!` when the table has the wrong size, has an entry that is not finite, is not symmetric, or is not positive semidefinite. Correct the table. Use a table that comes from a real fit or measurement.

**Example:**

```text
=UNCERTAIN.CORRELATED_VALUES({1},{-1}) | #NUM!: Input/value: not_positive_semidefinite
```

**Method:** It splits the table with a Cholesky factorisation and builds each value from shared base inputs.

### `ERF`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Call:** `=UNCERTAIN.ERF(value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value (an object of the add-in) | none | The input. | Any finite number. |

**Result:** An uncertain value. It has no unit.

**Errors:** No cell error from the add-in. Outside the limits, the result is NaN or infinite. No error is returned.

**Example:**

```text
=UNCERTAIN.ERF(x) | 0.84270079295 +/- 0.0415107497421
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `ERFC`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Call:** `=UNCERTAIN.ERFC(value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value (an object of the add-in) | none | The input. | Any finite number. |

**Result:** An uncertain value. It has no unit.

**Errors:** No cell error from the add-in. Outside the limits, the result is NaN or infinite. No error is returned.

**Example:**

```text
=UNCERTAIN.ERFC(x) | 0.15729920705 +/- 0.0415107497421
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `GAMMA`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Call:** `=UNCERTAIN.GAMMA(value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value (an object of the add-in) | none | The input. | Not zero and not a negative whole number. These are poles, where the derivative is NaN. A large value can overflow. |

**Result:** An uncertain value. It has no unit.

**Errors:** No cell error from the add-in. Outside the limits, the result is NaN or infinite. No error is returned.

**Example:**

```text
=UNCERTAIN.GAMMA(y) | 1 +/- 0.0845568670197
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

Not in this language: monte_carlo, add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

The functions in that line have no Excel form.

## Errors

Dispatch maps `UncertainError` through the Office error factory; hover messages say `Input/value: <statusName>`.

| Status | Excel cell | Meaning |
|---|---|---|
| `INVALID_STD_DEV` (1) | `#NUM!` | Negative or NaN standard deviation |
| `DIMENSION_MISMATCH` (2) | `#NUM!` | Covariance dimensions do not match |
| `NON_FINITE_COVARIANCE` (3) | `#NUM!` | A covariance entry is not finite |
| `NOT_SYMMETRIC` (4) | `#NUM!` | Asymmetric covariance matrix |
| `NULL_POINTER` (5) | `#NUM!` | Null boundary pointer or allocation failure |
| `NOT_POSITIVE_SEMIDEFINITE` (8) | `#NUM!` | Indefinite covariance matrix |
| `NOT_AN_INPUT` (10) | `#NUM!` | Operation requires an original input |
| Other thrown `UncertainError` statuses, including `UNKNOWN_ERROR` (7) and `VAR_ID_EXHAUSTED` (9) | `#VALUE!` | Internal or unclassified status |

No status selects `#N/A`. `OK` (0) returns normally. Rust panics trap instead of returning `PANIC` (6);
reload after a trap. Other JavaScript exceptions pass through unchanged. Successful floating-point results
may be NaN or infinity, without conversion to `#NUM!`.

To correct a `#NUM!` cell, check the covariance table first. It must be square, finite, symmetric and positive semidefinite. A `#VALUE!` cell means an internal fault. Reload the add-in.

## Number types

- Excel uses double precision (`f64`, 64-bit floating point numbers) only. The add-in has no single precision (`f32`) form.
- A result can be NaN (not a number) or infinite. The add-in does not turn these into `#NUM!`.
- An uncertain value shows as its nominal (best guess) and its standard deviation (usual size of the error).

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation-report.json) records test results of the Rust core against two references. The references are `uncertainties` 3.2.4 and mpmath 1.3.0 derivatives at 50 decimal digits. For arithmetic, the largest relative errors are `2.12e-15` and `3.16e-15`, in that order. For math functions, they are `9.53e-11` and `9.42e-14`. These are results for test cases. They are not bounds for each input. The add-in tests replay the results of the core through the add-in code.

## Release notes

Newest first. These are the changes that an Excel user can see.

- Unreleased: the WebAssembly module and JavaScript wrapper, which the add-in uses, are new. The add-in has seven functions: covariance, correlation, covariance matrix, correlated values, erf, erfc and gamma.
- 0.1.1 (2026-12-08) and 0.1.0 (2026-12-08): releases of the Rust crate. The Excel binding is not in them.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

## Technical notes

Text for maintainers. The [XLL page](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel-xll.md) holds the XLL install and technical text.

### Function table

The namespace is `UNCERTAIN`, double precision (`f64`) only. This table covers every `functions.json` id.
Arguments `a`, `b` and `value` are wrapper-owned uncertain objects. Without a worksheet serializer or independent-input
constructor, the example demonstrates Node dispatch; its formulas cannot be pasted into a workbook.

| Excel name | Arguments, units and ranges | Rust function |
|---|---|---|
| `UNCERTAIN.COVARIANCE` | `a, b`: uncertain values, each in its own unit, no numeric range restriction. Returns units of a times units of b. | `covariance` |
| `UNCERTAIN.CORRELATION` | `a, b`: uncertain values, possibly in different units, no numeric range restriction. Returns a dimensionless coefficient; NaN if either deviation is zero. | `correlation` |
| `UNCERTAIN.COVARIANCE_MATRIX` | `values`: list of uncertain values, including an empty list. Entry (i, j) has units of i times units of j; diagonal entries are variances. | `covariance_matrix` |
| `UNCERTAIN.CORRELATED_VALUES` | `nominals`: n doubles, each in its input's unit, any double accepted. `cov`: finite square n-by-n covariance matrix, symmetric and positive semidefinite, in product units. Singular matrices and empty inputs are allowed. Returns n correlated uncertain values. | `correlated_values` |
| `UNCERTAIN.ERF` | `value`: dimensionless uncertain value; derivative defined at every finite argument. Returns a dimensionless uncertain value. | `erf` |
| `UNCERTAIN.ERFC` | `value`: dimensionless uncertain value; derivative defined at every finite argument. Returns a dimensionless uncertain value. | `erfc` |
| `UNCERTAIN.GAMMA` | `value`: dimensionless uncertain value; nonpositive integers are poles with NaN derivative. Large arguments can overflow. Returns a dimensionless uncertain value. | `gamma` |

Use values from the same loaded module and free every input and result, including each correlated input.
The callback-taking wrapper `monteCarlo` (Rust `monte_carlo`), host callback `env.rm_wasm_host_call` and
wrapper `libm` helpers have no Excel form. See [WebAssembly](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/wasm.md) for ownership and callback rules.

### How it works

`excel/manifest.xml` declares the namespace, resources and long-lived shared runtime page `excel/src/functions.html`.
The page loads Office.js from Microsoft's CDN and `register.js`. After `Office.onReady`, registration fetches the
adjacent wasm, calls `setEngine`, installs the Office error factory and associates all seven ids.

`node excel/tools/addin.mjs functions-json` generates `functions.json` from the `@customfunction` JSDoc and TypeScript
signatures in `excel/src/`; `functions-json --check` detects stale metadata. Do not edit generated metadata by hand.
Dispatch uses `wasm/js/uncertain.js` and the C ABI in `wasm/` and `capi/` to call Rust; transcendental math uses `libm`.
The Excel layer adds no formulas or runtime dependency package. The build emits JavaScript, metadata, manifest,
wrapper and, when available, wasm in the manifest's directory layout.

### Build and sideload

Owner steps; these are not run by the gate as a sideload. With the Rust wasm target and host tools installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-uncertain-wasm
node excel/tools/addin.mjs build target/excel/dist
```

The build searches `target/wasm/`, then release and debug target directories. Before sideload, verify the intended
binary exists at `target/excel/dist/excel/src/ricemath_uncertain_wasm.wasm`; missing binaries produce a skip message.

1. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a certificate trusted by Excel.
2. Manifest URLs are placeholders at `https://localhost:3000/`; preserve their paths and update all URLs for another host.
3. In Excel, use Insert > Add-ins > Upload My Add-in; select `target/excel/dist/excel/manifest.xml`.
   The host needs CustomFunctionsRuntime 1.1 and SharedRuntime 1.1. Check runtime resources over HTTPS first.
4. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is an owner check, never a gate step.

### Lint and tests

Install development tools in the host prefix:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` selects another tools prefix. The gate never runs `npm install`.
Run `nice -n 10 tools/gate.sh` from the repository root.

The Excel steps are:

1. `functions-json --check`: committed metadata equals the JSDoc.
2. `tsc --strict --noEmit`: source and, with Node types installed, test types.
3. `eslint` with typescript-eslint strict rules and zero warnings, then `prettier --check excel`.
   Suppressions are checked even without optional tools; use only `// eslint-disable-next-line <rule> -- <reason>`.
4. `check-manifest`: local XML, GUID, version, namespace and resource paths; separate from online validation.
5. All `excel/tests/*.test.ts` under Node over wasm: dispatch, errors, oracle replay, metadata, manifest, build and docs.
   `RICEMATH_UNCERTAIN_WASM` names the binary; `RICEMATH_UNCERTAIN_RESULTS` names native replay results.
6. `node excel/tools/addin.mjs build target/excel/dist`.

Inspect optional-tool `SKIPPED` messages for coverage. Success exits zero and ends with `GATE GREEN`.
Run just the document tests after building wasm:

```sh
RICEMATH_UNCERTAIN_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

### Example

The example loads its first argument and calls `setEngine`. Dimensionless correlated inputs `x` and `y` have
nominals 1 and 2, deviations 0.1 and 0.2, and covariance 0.01. Six formulas exercise covariance, correlation, covariance matrix and
special functions. Uncertain results show nominal +/- deviation, rendered by Node rather than an Excel serializer.
Numbers use `String(Number(value.toPrecision(12)))`: up to twelve significant digits, without padding zeros.
The last rows show error cells and hover messages: a negative covariance diagonal produces `#NUM!`;
injecting `UNKNOWN_ERROR` through the mapper demonstrates `#VALUE!`, without a registered worksheet formula.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm
```

`excel/tests/docs.test.ts` checks output with document line diagnostics and verifies the source block below.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Value (nominal +/- standard deviation for uncertain results)
=UNCERTAIN.COVARIANCE(x,y) | 0.01
=UNCERTAIN.CORRELATION(x,y) | 0.5
=UNCERTAIN.ERF(x) | 0.84270079295 +/- 0.0415107497421
=UNCERTAIN.ERFC(x) | 0.15729920705 +/- 0.0415107497421
=UNCERTAIN.GAMMA(y) | 1 +/- 0.0845568670197
=UNCERTAIN.COVARIANCE_MATRIX(x,y) | 0.01, 0.01 ; 0.01, 0.04
=UNCERTAIN.CORRELATED_VALUES({1},{-1}) | #NUM!: Input/value: not_positive_semidefinite
Internal status demonstration | #VALUE!: Input/value: unknown_error
```

```ts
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

export function formatNumber(value: number): string {
  return String(Number(value.toPrecision(12)));
}

function cell(formula: string, evaluate: () => number | Uncertain): void {
  try {
    const value = evaluate();
    if (typeof value === "number") {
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
    const rows = covarianceMatrix([x, y]).map((row) => row.map(formatNumber).join(", "));
    console.log(`=UNCERTAIN.COVARIANCE_MATRIX(x,y) | ${rows.join(" ; ")}`);
    cell("=UNCERTAIN.CORRELATED_VALUES({1},{-1})", (): number => {
      const invalid = correlatedValues([1], [[-1]]);
      for (const value of invalid) value.free();
      throw new Error("Expected invalid covariance to fail");
    });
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
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
