# Changelog

## Unreleased

- Python ctypes package `python/` with f64 and f32 calls, fixture replay, thread checks and a checked example in `docs/python.md` (not published, no wheel).
- WebAssembly module `wasm/` with f64 and f32 JavaScript members, error details, fixture replay and a checked Node example in `docs/wasm.md` (private, not published).
- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_fluidtwophase.h`, every function in f64 and f32, optional caller-owned error details, not published).

## 0.1.0 (not yet published)

- Functions of release 0.1 (`f32` and `f64`):
  - homogeneous model: `homogeneous_void_fraction`, `homogeneous_density`, `mcadams_viscosity`,
    `lockhart_martinelli_xtt`, `slip_void_fraction`;
  - void fraction: `zivi_void_fraction`, `chisholm_void_fraction`, `smith_void_fraction`,
    `armand_void_fraction`, `lockhart_martinelli_void_fraction`, `drift_flux_void_fraction`,
    `rouhani_axelsson_void_fraction`;
  - friction: `martinelli_parameter`, `chisholm_liquid_multiplier`, `chisholm_gas_multiplier`,
    `lockhart_martinelli_gradient`, `friedel_multiplier`, `two_phase_froude_number`,
    `two_phase_weber_number`, `friction_gradient`, `muller_steinhagen_heck_gradient`;
  - separated flow: `void_weighted_density`, `momentum_density`, `hydrostatic_gradient`,
    `gas_velocity`, `liquid_velocity`;
  - flow quantities: `superficial_gas_velocity`, `superficial_liquid_velocity`, `equilibrium_quality`,
    `slip_quality`, `slip_ratio`.
- Root re-exports of the functions and correlation constants.
- Validation report: `examples/validation_report.rs` replays every function in both precisions; the
  gate compares its output with `docs/validation-report.json`.
- Repository seeded from the ricemath-fluid-particles seed (gate, rules, licences) with lint standard v1.
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, and the
  `Phases` type (densities and viscosities of the two phases, checked once).
- `homogeneous_void_fraction`, `homogeneous_density`, `mcadams_viscosity`, `lockhart_martinelli_xtt`
  and `slip_void_fraction`, with unit tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 26 functions; fixtures for all of them with an mpmath oracle, an
  independent mpmath route and `fluids` or numpy values; fixture, spec and lint checks in the gate.
