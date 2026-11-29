# ricemath-uncertain

Numbers with uncertainty in Rust. A value carries its standard uncertainty and the derivatives with respect to
the measured inputs it came from, so correlations are kept: `x - x` is exactly zero with zero uncertainty, and
`(x + y) / x` uses the covariance of numerator and denominator. This is the first-order (linear) method of the
GUM, the behaviour of the Python package `uncertainties`, with a Monte Carlo mode to check it.

## Status: started, nothing usable yet

The repository is seeded. The SkyBuild factory builds it row by row (`PLAN.md`). Nothing is on crates.io.

Planned for 0.1: arithmetic, the math functions of `f64` with derivatives, covariance and correlation,
correlated inputs, a Monte Carlo mode, `no_std` for microcontrollers, `f32` and `f64`, results bit-identical on
every platform (through `libm`), each function checked against `uncertainties` and against a 50-digit
calculation.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

Development cycle dev-001 started 2026-11-29 (standing pull request dev-001 to main).
