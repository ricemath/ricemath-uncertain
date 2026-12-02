Inspect the merged derivative and power implementation and its test coverage.
Reproduce the reported refurb failure using the declared project gate.
Fix issues within the five package files and derivative test, preserving generated fixtures.
Run focused checks and tools/gate.sh, and record the final outcome here.
The merged implementation is present; all 40 derivative/power tests pass in 0.28 s. Checking refurb and the package lint steps next.
Refurb reports two simplifications in the allowed _value.py and one in out-of-scope _mc.py. Removed redundant ctypes slice conversion and used chain.from_iterable for covariance flattening; full gate is running.
Scoped refurb now exits successfully for the implementation and derivative test. Passing __init__.py and __init__.pyi together triggers a duplicate-module diagnostic, so the stub is checked separately; no tool configuration or protected files changed.
Full Python tests found a scope blocker: 131 pass, but test_document_covers_sections_and_public_names fails because docs/python.md omits the required NotAnInputError export. That document is explicitly forbidden by this packet; preparing an owner decision instead of weakening the export or test.
Recorded NEEDS_OWNER.json: recommend a separate documentation task, preserving this immutable packet and the API coverage test. No forbidden document or test was modified; gate verification remains blocked on the missing documentation entry.
Final: stopped the remaining gate after confirming the protected documentation blocker. Forty derivative/power tests and 131 total Python tests pass; one documentation test fails. Scoped refurb, Ruff, formatting and diff checks pass; owner decision is recorded.
