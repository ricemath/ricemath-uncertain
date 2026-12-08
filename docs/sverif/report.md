SVERIF-2 report: ricemath-uncertain 0.1 against docs/sverif/dod.md, 2026-12-08

Evidence: `cargo test --offline --test sverif` (tests/sverif.rs) on 190 fresh points of
tests/sverif/generated/fresh_points.tsv (tools/sverif/fresh_points.py: route O through
tools/oracle/gen_route_o_math.py with mpmath 1.3.0; route X through `uncertainties` 3.2.4, one
download into target/sverif-venv). Fresh inputs are f32 numbers, none equal to a fixture input
after rounding to f32 or f64. "existing" = the gate's existing tests cover the statement.

| id | result | evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs:14-17 `pub use` |
| D1.2 | yes | src/lib.rs:21 under `feature = "mc"` |
| D1.3 | yes | src/lib.rs:27; tests/sverif.rs uses `UncertainN<f32, 2>` |
| D1.4 | yes | tests/sverif.rs `eval_f64` uses each operator; `impl ... for f64` src/uncertain.rs:1447 |
| D1.5 | yes | tests/sverif.rs `eval_f64` calls all 31 names |
| D1.6 | yes | tests/sverif.rs `eval_f32` calls 22 unary + 6 binary on f32 |
| D1.7 | yes | src/lib.rs:24,33,45-47 |
| D1.8 | yes | read PLAN.md |
| D1.9 | yes | upstream `__all__` printed; not in the crate: `ufloat_fromstr`, `UFloat`, `Variable`, `wrap`, `nan_if_exception`, `modified_operators`, `modified_ops_with_reflection`, `correlated_values_norm`, `correlation_matrix`; `umath` has no `__all__` in 3.2.4 |
| D1.10 | yes | grep of src capi/src wasm/src python/pyo3/src: empty; `grep -rnE 'todo!\|unimplemented!\|panic!' src/`: empty |
| D1.11 | yes | grep docs README.md: empty |
| D1.12 | SKIPPED | `cargo tree` not run (F3) |
| D1.13 | yes | gate builds thumbv7em-none-eabihf |
| D1.14 | yes | src/lib.rs:2 `forbid(unsafe_code)` without simd; src/lib.rs:37-43 `expect(unsafe_code, reason = ...)` allows src/simd/ (AGENTS.md 4.2) |
| D2.1 | yes | `d2_1_d2_3_fresh_points_route_o_f64` (add sub mul div neg) |
| D2.2 | yes | `d2_2_d2_4_fresh_points_route_x_f64` |
| D2.3 | no | F2; nominal against libm bit for bit SKIPPED (no libm in the test, F3) |
| D2.4 | yes | `d2_2_d2_4_fresh_points_route_x_f64`; rows where route X misses route O are skipped (tanh at +-19, gamma near 1.4616) |
| D2.5-D2.8 | SKIPPED | existing tests (tests/propagate.rs, tests/propagation_fixtures.rs); no fresh case (F3) |
| D2.9 | yes | `d4_1_d4_3_d2_9_properties` |
| D2.10-D2.15 | SKIPPED | existing tests only (tests/mc*.rs, tests/batch*.rs); not rerun with fresh data (F3) |
| D2.16 | yes | `d2_16_fresh_points_f32_rule` (docs/f32.md factor) |
| D3.1 | no | F1 |
| D3.2, D3.3 | yes | `d3_2_d3_3_correlated_values_errors` |
| D3.4, D3.5 | SKIPPED | existing tests only (F3) |
| D3.6-D3.9 | SKIPPED | existing tests/edge_inputs.rs, tests/math_boundary.rs; not reread (F3) |
| D3.10 | yes | `d3_10_out_of_domain_gives_nan` |
| D3.11, D3.12, D3.14, D3.15, D3.17 | SKIPPED | existing tests only (F3) |
| D3.13 | yes | `d3_13_input_rejects_bad_arguments` |
| D3.16 | yes | `d3_16_powi_zero_and_min` |
| D4.1-D4.3 | yes | `d4_1_d4_3_d2_9_properties` |
| D4.4-D4.18 | SKIPPED | existing tests/properties.rs; cross-target hash not run (F3) |
| D5.1-D5.3 | yes | header names: the 31 math names occur in capi/include/ricemath_uncertain.h |
| D5.4, D5.5 | yes | capi/tests name all 31 functions and the status words, except `LengthMismatch` (no batch in C) |
| D5.6-D5.8 | SKIPPED | wasm tests are data-driven replays; a name scan finds no function names; not run (F3) |
| D5.9-D5.11 | yes | go/*_test.go name all 31 functions; `NotAnInput` has no Go test (F3) |
| D5.12 | SKIPPED | go/cgo/*_test.go name 7 of 31 functions; replay not run (F3) |
| D5.13, D5.14 | yes | python/tests name all 31 functions and the error classes |
| D5.15, D5.16 | no | python/pyo3/tests do not name `VarIdExhausted`, `NotSymmetric`, `NotPositiveSemidefinite`, `NonFiniteCovariance`, `DimensionMismatch` (F3) |
| D5.17 | SKIPPED | no cross-binding hash run (F3) |
| D6.1, D6.3-D6.5 | yes | `python3 -I tools/lint/check_fn_docs.py`: "all public functions have required rustdoc sections"; full read SKIPPED (F3) |
| D6.2, D6.6, D6.7 | SKIPPED | not read (F3) |
| D7.1 | yes | header line of each fixture read by tests/sverif.rs |
| D7.2 | SKIPPED | regeneration not run (F3) |
| D7.3-D7.9 | SKIPPED | not checked in this row, except D7.7: gate ends GATE GREEN (F3) |

## Findings

- F1 (D3.1, grade C, error at a special value). `Uncertain::new(1.0, f64::INFINITY)` returns
  `Ok`; dod.md D3.1 expects `Err(InvalidStdDev)`. The doc of `new` (src/uncertain.rs) says only
  "negative or NaN". Test `d3_1_new_rejects_infinite_std_dev` (ignored).
- F2 (D2.3, grade C, regime change). gamma at x = 1.4615107774734497 and 1.4616892337799072
  (sides of the minimum, derivative near 0), sigma from the tsv: crate std dev
  5.938216477315258e-7 and 2.7933297115665936e-7; route O 5.938216477357219e-7 and
  2.7933297115516466e-7; relative error about 7e-12 and 5e-12, above the math_o.jsonl header
  tolerance 1e-13. Test `f2_regime_change_derivative_near_zero_route_o` (ignored).
- F3 (grade B, SKIPPED group). The statements marked SKIPPED above were not checked in this row
  (40-minute budget; no libm in tests/sverif.rs by the row Limits); pyo3 tests do not name five
  error variants; go/cgo and wasm replays name few functions. Tools missing: `cargo public-api`,
  `cargo llvm-cov` (coverage SKIPPED).

Run of the ignored tests (`cargo test --offline --test sverif -- --ignored`):

```
test d3_1_new_rejects_infinite_std_dev ... FAILED
test f2_regime_change_derivative_near_zero_route_o ... FAILED
  left: None
 right: Some(InvalidStdDev)
gamma x=1.4615107774734497 y=None: crate (8.856032007227628e-1, 5.938216477315258e-7) route O (0.8856032007227627, 5.938216477357219e-7)
gamma x=1.4616892337799072 y=None: crate (8.856031958073595e-1, 2.7933297115665936e-7) route O (0.8856031958073597, 2.7933297115516466e-7)
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 9 filtered out
```

SVERIF: C 2026-12-08 78110aba
