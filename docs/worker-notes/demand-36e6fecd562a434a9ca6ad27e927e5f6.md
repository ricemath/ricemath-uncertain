# Worker notes: UNCERTAIN-REFACTORY-9 (replay-math-test, gen-cases-arith, ...)

Plan: clear the lint v1 findings in the 10 listed files (Go gocritic/errcheck, ruff on two oracle generators),
keep behaviour and arithmetic order unchanged, lower tools/lint/baseline.txt and ruff-baseline.toml,
update MANIFEST sha256 lines for changed generators, keep tools/gate.sh green.

- start: reading AGENTS.md, baselines, lint tooling.
