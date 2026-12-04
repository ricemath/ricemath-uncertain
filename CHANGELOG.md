# Changelog

## Unreleased

- SIMD kernels now require the opt-in `simd` feature; the default scalar build forbids unsafe code.

- WebAssembly module `wasm/` (target wasm32-unknown-unknown, plain C ABI) and the JavaScript wrapper `wasm/js/` with TypeScript declarations; not published.
- C library: `rm_uncertain_monte_carlo` (Monte Carlo mode with a C callback).
- C library: `rm_uncertain_covariance_matrix` (covariance matrix of many handles).
- C library `capi/`: static and shared library, header `capi/include/ricemath_uncertain.h`, not published.

## 0.1.0 (not published yet; the owner publishes)

- Repository seeded from the ricemath-psychro template (gate, rules, licences).
- Feature `mc`: Monte Carlo mode (`monte_carlo`, `McResult`) with an in-crate deterministic generator.
- `UncertainN<T, N>` for `f32` and `f64`: `no_std` without `alloc`, fixture replay in both types (`docs/f32.md`); `libm` is no longer optional; no_std check crate in the gate.
- Version 0.1.0: README with a doc-tested example per feature, validation summary and limitations; `examples/validation_report.rs` writes `docs/validation-report.json` (per function and route: cases, largest relative error, tolerance), regenerated and compared by the gate; `CITATION.cff`; `include` list of the package; `docs/release-checklist-0.1.md`. `publish = false` stays until the owner publishes.
