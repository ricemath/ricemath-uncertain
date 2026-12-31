Fix the reported FURB118 finding in tools/rule_audit.py.
Preserve the existing audit behavior and task scope.
Run the focused audit checks and applicable Python lint checks.
Leave the full project gate to the factory as instructed.
Replaced the sort-key lambda with operator.itemgetter; focused audit, bibliography, lint, and Rust regression checks started.
Audit inventory (130 functions), audit self-test, bibliography check, and both Rust rule_audit tests passed. Full gate remains assigned to factory.
Finished: refurb, Ruff lint and formatting passed; reported FURB118 finding fixed without changing audit output. Factory must run full gate.
