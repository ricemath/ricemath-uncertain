# Choose a language binding

## Which one do I need?

Choose Rust for the core API and allocation-free fixed storage; choose pure Go
for a standard-library-only Go build. C, ctypes, pyo3, cgo and WebAssembly call
the Rust core. The table distinguishes API coverage from equal-bit guarantees.
Source links below were read directly; their linked headings are the locators.

In the coverage column, U means allocated `Uncertain`, N means `UncertainN`
(or Go's `Fixed[T]`), B means batch functions, MC means Monte Carlo, and CI means
correlated inputs. “Not documented” gives no guarantee.

| Language / binding | Build or install from the checkout | Coverage | Threads | Rust-core bits | Source document |
|---|---|---|---|---|---|
| Rust | Cargo path dependency; see installation below | U, N, B, MC (`mc` feature), CI | No thread policy stated in the guides | Core reference; batch equals scalar bits | [Core crate docs](../../src/lib.rs), [features](../../Cargo.toml), [batch results](../benchmarks.md) |
| C | `cargo build --release -p ricemath-uncertain-capi` | U, MC, CI; no N or B | Concurrent calls and shared reads; synchronize freeing and output writes | Uses the core; MC needs matching inputs, seed and callback | [C library](../c-api.md), [exported API](../../capi/include/ricemath_uncertain.h) |
| Python ctypes | Build C as above; `PYTHONPATH=python python3 python/examples/example.py` | U, MC, CI; no N or B | Releases Python lock during C calls; callbacks take it again | Arithmetic/math replay equal; MC callback math must match | [Python setup](../python.md#setup), [replay](../python.md#equal-bits) |
| Python pyo3 | `maturin build --offline --release -m python/pyo3/Cargo.toml` | U, MC, CI; arithmetic B; no N | Lock-release policy not documented | Oracle, MC and batch replay equal | [pyo3 package](../python.md#pyo3-package) |
| Go (pure) | Local `require` / `replace`; see below | U, N as allocated `Fixed[T]`, MC, CI; no B | Concurrency contract not documented | Arithmetic/covariance match; other transcendental functions and MC can differ | [Go use](../go.md#use), [API](../go.md#api), [bits](../go.md#results-and-bits) |
| Go cgo | Build C as above; enable cgo and a C compiler | U, MC, CI; no N or B | Synchronize `Close` with concurrent uses and copies | Rust libm; agreement tests use tolerances, not a blanket bit promise | [cgo package](../go.md#cgo-package) |
| JavaScript / WebAssembly | `cargo build --release --target wasm32-unknown-unknown -p ricemath-uncertain-wasm` | U, MC, CI; no N or B | One call at a time per instance; no threads | Arithmetic/math replay equal; MC callback math must match | [WebAssembly](../wasm.md), [wrapper API](../../wasm/js/uncertain.d.ts) |

The [platforms document](../platforms.md#release-ci-how-to-run) lists release CI
runners and emulated targets; it is not a promise that every binding is tested
on each target. The [batch benchmarks](../benchmarks.md) measure Rust batch
kernels, not a seven-binding speed comparison. Numbers vary per machine.

## Rust

Use a Cargo path dependency for this checkout. The crate documentation's
post-publication dependency example is:

```toml
ricemath-uncertain = "0.1.2"
```

If the registry does not have this version, use the [crate installation section](../../README.md#install-and-propagate-measurement-uncertainty)
(included by [the core crate](../../src/lib.rs)) to build it from the source; the snippet has no output.
For calculation examples, follow [allocated arithmetic](propagate-measurement-uncertainty.md),
[fixed storage](propagate-uncertainty-without-alloc.md),
[batch functions](propagate-uncertainty-over-slices-with-batch-functions.md), and
[Monte Carlo](check-uncertainty-with-monte-carlo.md).

Default features enable `std` and `alloc`; `Uncertain` needs `alloc`, while
`UncertainN<f32, N>` and `UncertainN<f64, N>` need neither. Monte Carlo needs
`mc` and allocation. Feature source: [Cargo manifest](../../Cargo.toml).
Fixed inputs require a consistent index basis; undefined active derivatives can
give NaN uncertainty. Source: [fixed-storage guide](propagate-uncertainty-without-alloc.md#avoid-index-and-precision-mistakes).

## C

Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-uncertain-capi
```

The [C example](../../capi/examples/example.c) is the document's calculation
example. Save that example as `prog.c`, then use the documented static link
command:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm -o prog
./prog
```

Expected output, copied unchanged:

```text
x * y: 6 1.47309198626562
x / y: 1.5 0.213600093632938
x - x: 0 0
sin(x): 0.141120008059867 0.395996998640178
correlation: -0.13506960331637
status: 1 invalid_std_dev
```

Free each owned handle exactly once; check statuses before using outputs.
The API cannot validate arbitrary non-null pointers, and allocation failure
stops the process. There is no fixed-size or microcontroller `no_std` API.
Sources: [build and link](../c-api.md#build-and-link-on-linux),
[example](../c-api.md#example), [pointer and thread rules](../c-api.md#pointer-panic-and-thread-rules),
and [limits](../c-api.md#not-yet-exposed).

## Python ctypes

The documented setup runs the checked example:

```sh
cargo build --release -p ricemath-uncertain-capi
PYTHONPATH=python python3 python/examples/example.py
```

Expected output, copied unchanged:

```text
x * y: 6 1.47309198626562
x / y: 1.5 0.213600093632938
x - x: 0 0
sin(x): 0.141120008059867 0.395996998640178
correlation: -0.13506960331637
status: 1 invalid_std_dev
monte carlo linear agrees: True
```

The package uses only the Python standard library, but needs the C shared
library. A prebuilt library needs no compiler; building it requires Rust.
Objects own handles through finalizers; keep them alive during use. Constructing
a new input does not preserve an existing input's correlations. Python `math`
callbacks can differ from Rust libm in the last bit.
Sources: [why ctypes](../python.md#why-ctypes), [setup](../python.md#setup),
[ownership](../python.md#ownership), [equal bits](../python.md#equal-bits),
and [checked example](../python.md#example).

## Python pyo3

Build the documented abi3 wheel for Python 3.11 and newer:

```sh
maturin build --offline --release -m python/pyo3/Cargo.toml
```

This is the pyo3 section's build example; it supplies no expected console output
or separate calculation snippet. It has the ctypes API names, parameters and
exception classes. Values from the two Python packages cannot mix.
Arithmetic batch functions use seven buffers with formats `d`, `f` and `i`;
NumPy is optional. The document gives no lock-release policy, so do not infer
one from ctypes. Source: [pyo3 package](../python.md#pyo3-package).

## Go (pure)

Use Go 1.24 or newer and adjust the local replacement to your clone:

```gomod
require github.com/ricemath/ricemath-uncertain-rust/go v0.0.0

replace github.com/ricemath/ricemath-uncertain-rust/go => ../ricemath-uncertain-rust/go
```

Import `fmt` and `github.com/ricemath/ricemath-uncertain-rust/go`, then put this
copied example body inside a function:

```go
x, err := uncertain.New(3, 0.4)
if err != nil {
	panic(err)
}
y, err := uncertain.New(2, 0.3)
if err != nil {
	panic(err)
}
sum, product := x.Add(y), x.Mul(y)
fmt.Printf("sum: %.3g +/- %.3g\n", sum.Nominal(), sum.StdDev())
fmt.Printf("product: %.3g +/- %.3g\n", product.Nominal(), product.StdDev())
```

Also import `errors` for the document's error-handling example:

```go
_, err := uncertain.New(1, -0.1)
fmt.Println("invalid deviation:", errors.Is(err, uncertain.ErrInvalidStdDev))
```

Together they print the document's expected output:

```text
sum: 5 +/- 0.5
product: 6 +/- 1.2
invalid deviation: true
```

There are no third-party dependencies or Rust feature flags. `Fixed[T]` uses
allocated slices, so it does not provide Rust's allocation-free storage.
Batch functions have no Go counterpart. Go `math` transcendental functions and
Monte Carlo normal draws can differ from Rust libm in the last bits.
Sources: [use](../go.md#use), [API and limits](../go.md#api),
[results and bits](../go.md#results-and-bits), and [example](../go.md#example).

## Go cgo

The cgo section starts by building the C static library:

```sh
cargo build --release -p ricemath-uncertain-capi
```

This build example has no expected console output or client calculation
snippet in the document. Import
`github.com/ricemath/ricemath-uncertain-rust/go/cgo` as `uncertaincgo`, enable
cgo and provide a C compiler. The package links the static library plus `dl`,
`pthread` and `m`; with `CGO_ENABLED=0` only its package comment builds.

Call `Close` promptly. Copies share a handle, so closing one closes all copies;
`Clone` owns a separate handle and retains correlations. Synchronize closing
with every concurrent use. Monte Carlo crosses C to Go for every sample;
do not retain its callback input slice. Choose cgo for Rust libm results or
C integration and measure your workload before choosing it for speed.
Source: [cgo build, ownership and limits](../go.md#cgo-package).

## JavaScript / WebAssembly

After the build command in the table, the smallest Node loading example is:

```js
import { load } from './wasm/js/uncertain.js';
import { readFileSync } from 'node:fs';

const path = 'target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm';
const api = await load(readFileSync(path));
```

This loading snippet prints nothing. To run the checked calculation example:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm
```

Expected output, copied unchanged:

```text
x * y: 6 1.47309198626562
x / y: 1.5 0.213600093632938
x - x: 0 0
sin(x): 0.141120008059867 0.395996998640178
correlation: -0.13506960331637
status: 1 invalid_std_dev
monte carlo x * y: 6.05612911944034 1.48435331583371
```

Free inputs, clones and results in `finally` blocks; pass values from the same
loaded instance. A Rust panic traps: reload the module and create new values.
The gate tests Node, not a browser. One instance has no threads. Use `api.libm`
for `exp`, `ln`, `sin` and `cos` in MC callbacks when matching Rust bits;
JavaScript `Math` functions do not promise equal bits.
Sources: [build](../wasm.md#build), [load](../wasm.md#load),
[ownership](../wasm.md#names-values-and-ownership), [traps](../wasm.md#errors-and-traps),
[callbacks](../wasm.md#callbacks-and-the-monte-carlo-mode), and [example](../wasm.md#example).
