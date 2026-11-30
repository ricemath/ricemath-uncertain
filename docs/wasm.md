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
| 3 | replay of the oracle cases under Node, bit compare | open |
| 4 | Monte Carlo mode through one host import | open |
| 5 | full document, Node example, README | open |
