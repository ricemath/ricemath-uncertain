# Changelog

## Unreleased

- Repository seeded from the ricemath-psychro template (gate, rules, licences).
- Feature `mc`: Monte Carlo mode (`monte_carlo`, `McResult`) with an in-crate deterministic generator.
- `UncertainN<T, N>` for `f32` and `f64`: `no_std` without `alloc`, fixture replay in both types (`docs/f32.md`); `libm` is no longer optional; no_std check crate in the gate.
