# Changelog

## Unreleased

- SIMD kernels now require the opt-in `simd` feature; default builds use scalar kernels and forbid unsafe code.

- C library `capi/`: static and shared library, header `capi/include/ricemath_roots.h`, not published.
- C library error details: `rm_roots_error`, `rm_roots_error_f32` and the `rm_roots_<solver>_detail` functions.
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/roots`, private, not published); the problem catalog replays under Node with the bits of the Rust core.

## 0.1.0

- One-dimensional root finding for `f32` and `f64`: bisection, Brent, TOMS 748,
  Chandrupatla, ITP, Ridders, safeguarded Newton and Halley, and bracket expansion.
- Root-level solver exports, configurable tolerances, typed outcomes and errors.
- Allocation-free `no_std` support with `libm` as the only dependency.
- Independent oracle and SciPy fixture checks, bracket properties, and a
  reproducible validation report with measured closure evaluation counts.
- Usage examples, package include list, and first-release dry-run checklist.
  Publication remains disabled; the owner publishes.
