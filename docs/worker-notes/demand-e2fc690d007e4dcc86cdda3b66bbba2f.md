This attempt reduces the C API patch to the 400-line budget while preserving behavior.
I will inspect the existing implementation, consolidate repeated helpers and tests, and run the declared gate.
Only task files and this required work record will be changed.
Consolidated export shapes and C-call test helpers; focused tests passed. A nested unsafe warning was found and removed; status declarations now generate both constants and names.
Focused tests pass after sharing status/error declarations and export boundaries; reducing the remaining line count before the full gate.
The implementation is down to 365 lines; focused tests pass without warnings. The declared offline gate is running, including all workspace importers and feature checks.
Full declared gate passed with its final line gate: green. Final edits only clarify comments; formatting and diff checks are clean. Core input errors return statuses; floating-point domain cases yield values rather than panicking.
Finished: C API source is 361 lines, required behavior tests pass, and the final full gate ends gate: green. Only the C API source and this required work record changed in this attempt.
