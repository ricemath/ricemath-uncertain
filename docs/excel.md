# Excel add-in

## Status

Nothing is published: no AppSource listing or npm release exists. The Office.js
add-in is the current Excel binding; the native XLL chain follows. The package
`@ricemath/uncertain-excel` is private. Node tests exercise the dispatch over the
real WebAssembly module without Excel. They do not prove workbook behavior or
that a particular Excel installation accepts the manifest.

## Functions

The namespace is `UNCERTAIN`. All calculations use double precision (`f64`);
there is no single-precision Excel interface. These are all the ids in
`excel/generated/functions.json`. Arguments named `a`, `b` and `value` are
wrapper-owned uncertain values, not plain worksheet numbers or text strings.
The present interface has no worksheet serialization for these objects and no
worksheet constructor for an independent nominal/deviation pair. The formulas
in the example describe the dispatch with objects supplied by Node; they are
not a complete workbook that can be pasted into Excel.

| Excel name | Arguments, units and ranges | Rust function |
|---|---|---|
| `UNCERTAIN.COVARIANCE` | `a, b`: uncertain values, each in its own unit, no numeric range restriction. Returns units of a times units of b. | `covariance` |
| `UNCERTAIN.CORRELATION` | `a, b`: uncertain values, possibly in different units, no numeric range restriction. Returns a dimensionless coefficient; NaN if either deviation is zero. | `correlation` |
| `UNCERTAIN.COVARIANCE_MATRIX` | `values`: list of uncertain values, including an empty list. Entry (i, j) has units of i times units of j; diagonal entries are variances. | `covariance_matrix` |
| `UNCERTAIN.CORRELATED_VALUES` | `nominals`: n doubles, each in its input's unit, any double accepted. `cov`: finite square n-by-n covariance matrix, symmetric and positive semidefinite, in product units. Singular matrices and empty inputs are allowed. Returns n correlated uncertain values. | `correlated_values` |
| `UNCERTAIN.ERF` | `value`: dimensionless uncertain value; derivative defined at every finite argument. Returns a dimensionless uncertain value. | `Uncertain::erf` |
| `UNCERTAIN.ERFC` | `value`: dimensionless uncertain value; derivative defined at every finite argument. Returns a dimensionless uncertain value. | `Uncertain::erfc` |
| `UNCERTAIN.GAMMA` | `value`: dimensionless uncertain value; nonpositive integers are poles with NaN derivative. Large arguments can overflow. Returns a dimensionless uncertain value. | `Uncertain::gamma` |

Values passed to a dispatch call must come from the same loaded module. Node
callers must free every input and result, including each correlated input.
Cloning preserves correlations. Making an independent input creates a new
identity. The callback-taking `monteCarlo` wrapper and Rust `monte_carlo`
function have no Excel form. The host callback `env.rm_wasm_host_call` and the
wrapper's `libm` helpers also have no Excel ids. See [WebAssembly](wasm.md) for
the full wrapper API and callback ownership rules.

## Errors

The dispatch translates `UncertainError` statuses through the installed Office
error factory. Excel receives a custom error with a hover message of
`Input/value: <statusName>`, for example
`Input/value: not_positive_semidefinite`.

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

`#N/A` is supported by the Office error factory but no current status selects
it. Success (`OK`, 0) returns normally. A Rust panic traps in WebAssembly;
it does not return `PANIC` (6). Reload the module after a trap. JavaScript
`TypeError`, `RangeError` and other non-status exceptions pass through the
dispatch unchanged. The add-in does not explicitly map those to a cell error.
A floating-point domain error can return NaN or infinity with success status;
there is no blanket conversion of such results to `#NUM!`.

## How it works

`excel/manifest.xml` declares the `UNCERTAIN` namespace, the custom function
resources, and a long-lived shared runtime. Its runtime page,
`excel/src/functions.html`, loads Office.js and `register.js`. After
`Office.onReady`, the registration module fetches
`ricemath_uncertain_wasm.wasm` beside the page, calls `setEngine`, installs the
Office error factory and associates all seven ids with their dispatch functions.

`excel/tools/addin.mjs functions-json` generates `functions.json` from the
`@customfunction` JSDoc and TypeScript signatures in `excel/src/`.
`functions-json --check` detects stale committed metadata without rewriting it.
The generated file describes ids, arguments, scalar/matrix shapes and results;
do not edit it by hand.

Dispatch uses `wasm/js/uncertain.js`, which calls the plain C ABI compiled in
`wasm/`. The C boundary in `capi/` calls the Rust core; transcendental math uses
`libm`. The Excel layer adds no numerical formulas and no runtime dependency
package. Office.js is loaded by the runtime page from Microsoft's CDN inside
Excel. The build emits JavaScript, metadata, the manifest, wrapper and, when
available, the wasm binary in the directory layout used by the manifest.

## Build and sideload

Owner steps; these are not run by the gate as a sideload or deployment. The gate
checks the local build only. From the repository root, with the Rust wasm target
and the host JavaScript tools installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-uncertain-wasm
node excel/tools/addin.mjs build target/excel/dist
```

The build looks for the wasm binary in `target/wasm/`, then in the release and
debug target directories. Ensure the copied
`target/excel/dist/excel/src/ricemath_uncertain_wasm.wasm` is the intended build;
a missing binary produces a skip message, so check its presence before sideload.

1. Serve `target/excel/dist` as the HTTPS document root on `localhost:3000`,
   using a certificate trusted by the Excel host.
2. The manifest URLs beginning with `https://localhost:3000/` are placeholders,
   not a deployed service. Keep their directory layout when serving locally;
   for another host, the owner must update the URLs consistently.
3. In Excel, use Insert > Add-ins > Upload My Add-in and select
   `target/excel/dist/excel/manifest.xml`. Use an Excel host with
   CustomFunctionsRuntime 1.1 and SharedRuntime 1.1 support. Check its runtime
   page and resources over HTTPS before trying function registration.
4. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
   is an owner check, separate from the local checker and never run by the gate.

The gate does not install certificates, start an HTTPS server, open Excel,
sideload an add-in, or publish to AppSource or npm.

## Lint and tests

Install development tools in the host prefix, outside the add-in:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another tools prefix. No `npm install` runs in
the gate. Run the project check from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Excel steps are:

1. `functions-json --check`: committed metadata equals the JSDoc.
2. `tsc --strict --noEmit`: source and, with Node types installed, test types.
3. `eslint` with typescript-eslint strict rules and zero warnings, then
   `prettier --check excel`; every suppression is checked even without optional
   lint tools. The only lint exception syntax is
   `// eslint-disable-next-line <rule> -- <reason>`.
4. `check-manifest`: local XML structure, GUID, package version, namespace and
   known resource paths; this is not the online Office schema validator.
5. All `excel/tests/*.test.ts` under Node over the compiled wasm, with
   `RICEMATH_UNCERTAIN_WASM` naming the binary and `RICEMATH_UNCERTAIN_RESULTS`
   naming the native replay results. Tests cover dispatch, status translation,
   oracle replay, metadata, manifest, build and this document's example.
6. `node excel/tools/addin.mjs build target/excel/dist`.

Optional missing tools produce `SKIPPED` messages. Inspect those messages when
assessing coverage. A successful gate exits zero and ends with `GATE GREEN`.
To run just the document tests after building wasm:

```sh
RICEMATH_UNCERTAIN_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

## Example

The Node example loads the module named by its first argument and calls
`setEngine`. It creates dimensionless correlated inputs with nominals 1 and 2,
standard deviations 0.1 and 0.2, and covariance 0.01. The names `x` and `y`
in the table refer to those wrapper objects. Five formulas illustrate the
covariance/correlation and special-function dispatch. Uncertain results show
nominal value and standard deviation; this text rendering is provided by the
example, not by an Excel object serializer.

Numbers use `String(Number(value.toPrecision(12)))`, retaining up to twelve
significant digits without padding zeros. The last two rows show error cells
and their hover messages: the first uses a negative covariance diagonal; the
second injects `UNKNOWN_ERROR` through the status mapper to demonstrate
`#VALUE!`. It is not a registered worksheet formula.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm
```

`excel/tests/docs.test.ts` checks every output line, reporting its document line
on a difference, and verifies that the TypeScript block equals the source.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Value (nominal +/- standard deviation for uncertain results)
=UNCERTAIN.COVARIANCE(x,y) | 0.01
=UNCERTAIN.CORRELATION(x,y) | 0.5
=UNCERTAIN.ERF(x) | 0.84270079295 +/- 0.0415107497421
=UNCERTAIN.ERFC(x) | 0.15729920705 +/- 0.0415107497421
=UNCERTAIN.GAMMA(y) | 1 +/- 0.0845568670197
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
import { correlatedValues, correlation, covariance, erf, erfc, gamma } from "../src/functions.ts";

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
