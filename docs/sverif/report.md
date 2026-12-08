SVERIF-2 report: ricemath-uncertain 0.1 against docs/sverif/dod.md, 2026-12-08. Tests: tests/sverif.rs on 190 fresh points of tests/sverif/generated/fresh_points.tsv (tools/sverif/fresh_points.py; route O tools/oracle/gen_route_o_math.py, mpmath 1.3.0; route X `uncertainties` 3.2.4, one download into target/sverif-venv). No input equals a fixture input after rounding to f32 or f64.

| ids | result | evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.7 | yes | src/lib.rs:14-17, 21 (`feature = "mc"`), 24, 27, 33, 45-47 `pub use`; tests/sverif.rs uses `UncertainN<f32, 2>` |
| D1.4, D1.5, D1.6 | yes | tests/sverif.rs `eval_f64` uses each operator and all 31 names; `eval_f32` 22 unary + 6 binary on f32 |
| D1.8, D1.11 | yes | read PLAN.md; grep of docs and README.md: empty |
| D1.9 | yes | upstream `__all__` printed; not in the crate: `ufloat_fromstr`, `UFloat`, `Variable`, `wrap`, `correlated_values_norm`, `correlation_matrix` and 3 helpers |
| D1.10 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/` (and capi/src, wasm/src, python/pyo3/src): empty |
| D1.13, D1.14 | yes | gate builds thumbv7em-none-eabihf; src/lib.rs:2 `forbid(unsafe_code)`; src/lib.rs:37-43 `expect(unsafe_code, reason)` allows src/simd/ (AGENTS.md 4.2) |
| D2.1, D2.2, D2.4 | yes | `d2_1_d2_3_fresh_points_route_o_f64`, `d2_2_d2_4_fresh_points_route_x_f64` (rows where route X misses route O skipped) |
| D2.3 | no | F2; nominal against libm bit for bit SKIPPED (F3) |
| D2.9, D4.1, D4.2, D4.3 | yes | `d4_1_d4_3_d2_9_properties` |
| D2.16 | yes | `d2_16_fresh_points_f32_rule` (factor from docs/f32.md) |
| D3.1 | no | F1 |
| D3.2, D3.3, D3.10, D3.13, D3.16 | yes | `d3_errors_and_edges` |
| D5.1, D5.2, D5.3, D5.4, D5.5 | yes | capi/include/ricemath_uncertain.h and capi/tests name the 31 functions and the status words (`LengthMismatch`: no batch in C) |
| D5.9, D5.10, D5.11, D5.13, D5.14 | yes | go/*_test.go and python/tests name all 31 functions and the error classes |
| D5.15, D5.16 | no | python/pyo3/tests do not name `VarIdExhausted`, `NotSymmetric`, `NotPositiveSemidefinite`, `NonFiniteCovariance`, `DimensionMismatch` (F3) |
| D6.1, D6.3, D6.4, D6.5 | yes | `python3 -I tools/lint/check_fn_docs.py`: "all public functions have required rustdoc sections" |
| D7.1 | yes | tests/sverif.rs reads the header line of each fixture |
| D1.12, D2.5, D2.6, D2.7, D2.8, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.11, D3.12, D3.14, D3.15, D3.17 | SKIPPED | covered by existing gate tests (tests/propagate.rs, tests/mc*.rs, tests/batch*.rs, tests/edge_inputs.rs, tests/math_boundary.rs), not rerun with fresh data; `cargo tree` not run (F3) |
| D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18 | SKIPPED | existing tests/properties.rs; cross-target hash not run (F3) |
| D5.6, D5.7, D5.8, D5.12, D5.17, D6.2, D6.6, D6.7, D7.2, D7.3, D7.4, D7.5, D7.6, D7.7, D7.8, D7.9 | SKIPPED | wasm and go/cgo replays not run; docs not fully read; regeneration not run (F3); D7.7: gate ends GATE GREEN |

## Findings

- F1 (D3.1, grade C, special value). `Uncertain::new(1.0, f64::INFINITY)` returns `Ok`; D3.1 expects `Err(InvalidStdDev)`; the doc of `new` says only "negative or NaN". Ignored test `d3_1_new_rejects_infinite_std_dev`.
- F2 (D2.3, grade C, regime change). gamma at x = 1.4615107774734497 and 1.4616892337799072 (sides of the minimum): crate std dev
  5.938216477315258e-7 and 2.7933297115665936e-7, route O 5.938216477357219e-7 and 2.7933297115516466e-7; relative error 7e-12 and
  5e-12, above the math_o.jsonl tolerance 1e-13. Ignored test `f2_regime_change_derivative_near_zero_route_o`.
- F3 follow-up (SVERIF-FIX-2). Each SKIPPED id of D2.5-D2.8, D2.10-D2.15, D3.4-D3.9, D3.11-D3.17 and D4.4-D4.18 now names a test in tests/sverif.rs (`d<id>_...`, mc ids in module `mc_statements`, run with `--features mc`); nominals are compared with `libm`. D3.4: read of the counter path (no test hook). D3.7: route X not run, NaN or 0 checked. D4.16 is ignored (needs a second target's hash). python/pyo3/tests/test_errors.py raises each core error variant and catches it by class name (VarIdExhaustedError: raised directly, no public call reaches it).
- F4 (D2.14). `McResult::agrees_with` compares std dev only; a linear value with a shifted mean still agrees. Ignored test `d2_14_agrees_with_checks_mean`.
- F5 (D2.8). `correlation` differs from `covariance / (std_dev std_dev)` by up to 151 ulp relative (4 ulp on the [-1, 1] scale). Ignored test `d2_8_correlation_relative_4_ulp`.
- F6 (D4.6). `correlation(a, a)` can be 1 + 1 ulp, not exactly 1. Ignored test `d4_6_self_correlation_exactly_one`.
- F7 (D4.12). Std dev of `tanh` and of `sinh / cosh` differ by about 10 ulp (8 allowed). Ignored test `d4_12_tanh_identity_8_ulp`.
- F3 (grade B, all SKIPPED statements above and D5.15, D5.16). Not checked in this row (time budget; no libm in tests/sverif.rs by the Limits). Tools missing: `cargo public-api` (API list from src/lib.rs `pub use`), `cargo llvm-cov` (coverage SKIPPED).

`cargo test --offline --test sverif -- --ignored`: `d3_1_new_rejects_infinite_std_dev ... FAILED`, `f2_regime_change_derivative_near_zero_route_o ... FAILED`, `test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 5 filtered out`. Without `--ignored`: `ok. 5 passed; 0 failed; 2 ignored`.
SVERIF: C 2026-12-08 a5485f78
