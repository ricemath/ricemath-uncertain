# WebAssembly and JavaScript

The module is the C library compiled for `wasm32-unknown-unknown`.
It exports each function of `capi/include/ricemath_uncertain.h` with the same name,
arguments and status codes, plus `memory`, `rm_wasm_alloc` and `rm_wasm_free`.
Build with `cargo build --release --target wasm32-unknown-unknown -p ricemath-uncertain-wasm`;
the output is `target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm`.
Pointers and `size_t` are 32-bit offsets into `memory`; free allocated buffers with
the same size passed to `rm_wasm_alloc`.
A Rust panic is a WebAssembly trap, so status 6 does not return.

The ES module wrapper `wasm/js/uncertain.js` has hand-written declarations in
`wasm/js/uncertain.d.ts`. Names use camelCase after removing `rm_uncertain_`:
`exp_m1` becomes `expM1`, `ln_1p` becomes `ln1p`, `std_dev` becomes `stdDev`,
and `new` becomes `create`. Call `free()` on every value and result: JavaScript
has no destructor that runs at a known time.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | crate `wasm/`, exports of the C library, export check | done |
| 2 | JavaScript wrapper `wasm/js/` and `.d.ts` | done |
| 3 | replay of the oracle cases under Node, bit compare | done |
| 4 | Monte Carlo mode through one host import | done |
| 5 | full document, Node example, README | open |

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
