I will inspect the repository plan and the lint walk to locate exception counting and attribute checks.
I will exclude vendor/generated from the lint inventory and add a focused regression check within the allowed paths.
I will inspect gate walkers for Python lint scope, then run focused checks and tools/gate.sh if prerequisites permit.
This keeps the generated vendor snapshot out of lint bookkeeping while preserving other project checks.
The source inventory walk now prunes vendor/generated, and the self-test creates a vendor Rust file with an allow attribute and compares counts.
The gate's repository-wide Python ruff file list prunes vendor/generated as well.
Focused checker/self-test runs stop on an existing ruff baseline mismatch for tools/lint/check_lints.py (F821); gate stops earlier because aarch64-unknown-linux-gnu is not installed.
Next: inspect final diff and preserve the tested changes; no fixture or src files were edited.
