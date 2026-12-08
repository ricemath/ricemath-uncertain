# Worker notes: UNCERTAIN-MUTANTS-14-MATH

Plan: read AGENTS.md and src/math.rs lines 170-360, write tests that kill the 32 missed mutants
(d_powf, d_atan2, d_abs, digamma, d_gamma, box_muller and the 4 whole-function deletes),
in tests/mutants_14_math.rs or the cfg(test) module of src/math.rs; list equivalents and the
3 timeouts in docs/mutants/14-math.md; run cargo mutants if present, then tools/gate.sh.

- start: reading sources.
