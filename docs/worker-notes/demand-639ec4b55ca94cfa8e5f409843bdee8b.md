Plan: gen_php.py generates declarations+wrappers+table; php/gate.sh; tests; README.
t1: read sources; building lib; writing gen_php.py + php/src helpers
- 2026-12-28T01:36:46Z launcher: no commit for 61 s; 123 s elapsed. Files changed so far: docs/worker-notes/demand-639ec4b55ca94cfa8e5f409843bdee8b.md.
t2: wrote php/src hand files (Library, Marshal, Value, Exception, autoload); next gen_php.py
t3: generator + wrappers work against lib (smoke ok); next ruff, gate.sh, tests, README
t4: ruff+lint ok, coverage test ok; writing replay/errors/loader/page tests, gate.sh, README
t5: tests, gate.sh, README, composer written; running php/gate.sh
t6: php/gate.sh green, SKIPPED path ok, check_pages/lints/ruff ok. done.
