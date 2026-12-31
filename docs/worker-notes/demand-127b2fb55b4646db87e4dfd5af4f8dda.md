Inspect CI template regression and its expected copy after merged head.
Read task context and identify exact workflow prerequisite changes.
Update only scoped workflow/template assertions needed by the existing failure.
Run focused prerequisite checks, not whole gate, per run instructions.
Template regression test failed because release-ci has intentional C build and soname additions.
Updated assertion to verify those prerequisites and normalize only those differences for template comparison.
Focused test and all 89 gate prerequisite tests pass; whole gate intentionally not run per session rule.
Final check: prerequisite suite passes 89/89 and diff whitespace check passes; finish with factory gate pending.
