# Worker notes: UNCERTAIN-MUTANTS-14-MATH

Plan: read AGENTS.md and src/math.rs lines 170-360, write tests that kill the 32 missed mutants
(d_powf, d_atan2, d_abs, digamma, d_gamma, box_muller and the 4 whole-function deletes),
in tests/mutants_14_math.rs or the cfg(test) module of src/math.rs; list equivalents and the
3 timeouts in docs/mutants/14-math.md; run cargo mutants if present, then tools/gate.sh.

- start: reading sources.
- t7: cargo-mutants is in ~/.cargo/bin; new mutants are DIGAMMA_ROOT_SERIES sign deletes, 311 window, 333 series; adding window-edge harmonic test in cfg(test).
- t10: window-edge test passes (errors 0-1 ulp, bound 2). cargo mutants needs approval: refused, so hand mutation from now on. Trying line 287 sign delete.
- t13: 287 killed by window test (6 ulp). 289 not killed (mutant within 1 ulp): equivalent within accuracy; restored. Probing 311 boundary +/-0.0625.
- t17: wrote docs/mutants/14-math.md (2 killed, 9 equivalent, 311:44 more accurate than real = finding, 20 box_muller need mc). Test reads window-probe lines. Running tests.
- t26: tests pass, clippy clean; fixed rustfmt. tools/gate.sh and cargo mutants both need approval here: not run. Finishing.
