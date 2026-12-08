Plan: run cargo mutants on src/math.rs to see which of the 30 are still missed.
Then add tests (tests/mutants_16_math.rs or the cfg(test) module for private fns) and docs/mutants/16-math.md.
Why: tests only; src/ outside cfg(test) stays unchanged.
