Implement the MATLAB slice, buffer and guarded callback wrappers within the named task paths.
Read the plan, provenance, C API contract and existing generator before changing code.
Write or extend shape/error tests first, verify generated output, then run the project gate.
Keep callback exceptions inside MATLAB until the C library returns and preserve their identifiers.
Initial review: the merged checkout already contains all three wrappers and shape tests; checking behavior and lint before targeted fixes.
Existing shape tests pass (5/5); generator check and all miss_hit checks pass. Starting the full gate and expanding callback edge coverage.
