# Guide index

Pages that answer one task each. Grouped like the [README](../../README.md#what-you-can-compute).

## Pages

- [Choose a language binding](choose-a-language-binding.md): compare Rust, C, Python ctypes, pyo3, Go, cgo and WebAssembly.

- [Propagate measurement uncertainty](propagate-measurement-uncertainty.md): add, subtract, multiply and divide uncertain values and keep correlations.
- [Compute covariance and correlated inputs](compute-covariance-and-correlated-inputs.md): covariance, correlation and `correlated_values` with Cholesky factorization.
- [Propagate uncertainty through math functions](propagate-uncertainty-through-math-functions.md): logarithm, power, trigonometry, `erf`, `erfc` and `gamma`.
- [Check uncertainty with Monte Carlo](check-uncertainty-with-monte-carlo.md): compare linear propagation with a sampled result for normal inputs.
- [Propagate uncertainty without an allocator](propagate-uncertainty-without-alloc.md): fixed-size `UncertainN` for `no_std`.
- [Propagate uncertainty over slices with batch functions](propagate-uncertainty-over-slices-with-batch-functions.md): `add_batch`, `mul_batch`, `variance_batch` and related functions.
- [Ratio of two measured numbers](ratio-of-two-measured-numbers.md): honest limits for `a / b` when `b` is very uncertain.

## Which function do I need?

| Question or synonym | Page |
|---|---|
| Language binding, Rust, C, ctypes, pyo3, Go, cgo, JavaScript, WebAssembly | [Choose a language binding](choose-a-language-binding.md) |
| Error propagation, measurement uncertainty, GUM first order, `+ - * /` | [Propagate measurement uncertainty](propagate-measurement-uncertainty.md) |
| Covariance, correlation coefficient, covariance matrix, `correlated_values`, Cholesky | [Covariance and correlated inputs](compute-covariance-and-correlated-inputs.md) |
| `ln`, `log10`, `sqrt`, `powf`, `sin`, `atan2`, `erf`, `erfc`, `gamma` | [Math functions](propagate-uncertainty-through-math-functions.md) |
| Monte Carlo, JCGM 101, sampling, quantiles, `monte_carlo` | [Monte Carlo](check-uncertainty-with-monte-carlo.md) |
| `no_std`, no allocator, `f32`, embedded, `UncertainN` | [Without an allocator](propagate-uncertainty-without-alloc.md) |
| Arrays, slices, vectorised, SIMD kernel, `batch_kernel`, `covariance_batch` | [Batch functions](propagate-uncertainty-over-slices-with-batch-functions.md) |
| Ratio, quotient, Fieller, interval with no end, `ratio_interval` | [Ratio of two measured numbers](ratio-of-two-measured-numbers.md) |

## Pages still to write

None. Every task group in the README has a page.
