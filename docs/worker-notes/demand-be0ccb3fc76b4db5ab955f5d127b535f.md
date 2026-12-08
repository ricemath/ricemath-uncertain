Plan: kill the 40 mutants with tests only. Numeric: public API tests. SIMD: #[path] include in the new test file (like row 15), private-fn tests in cfg(test) modules; NEON checked with cross cargo-mutants under qemu.
- read sources; found row-15 precedent; writing tests now.
- 2026-12-08T22:07:41Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: docs/mutants/17-aarch64-src-mod.md, docs/worker-notes/demand-be0ccb3fc76b4db5ab955f5d127b535f.md, src/simd/aarch64.rs, src/simd/mod.rs, tests/mutants_17_aarch64_src_mod.rs.
