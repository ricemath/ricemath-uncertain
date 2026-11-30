This attempt reduces the C API patch to the 400-line budget while preserving behavior.
I will inspect the existing implementation, consolidate repeated helpers and tests, and run the declared gate.
Only task files and this required work record will be changed.
Consolidated export shapes and C-call test helpers; focused tests passed. A nested unsafe warning was found and removed; status declarations now generate both constants and names.
Focused tests pass after sharing status/error declarations and export boundaries; reducing the remaining line count before the full gate.
