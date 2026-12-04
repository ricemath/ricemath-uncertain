Implement the MATLAB slice, buffer and guarded callback wrappers within the named task paths.
Read the plan, provenance, C API contract and existing generator before changing code.
Write or extend shape/error tests first, verify generated output, then run the project gate.
Keep callback exceptions inside MATLAB until the C library returns and preserve their identifiers.
Initial review: the merged checkout already contains all three wrappers and shape tests; checking behavior and lint before targeted fixes.
Existing shape tests pass (5/5); generator check and all miss_hit checks pass. Starting the full gate and expanding callback edge coverage.
Expanded test_shapes.m to nine passing tests: deferred exceptions, malformed callback outputs, nested MEX calls and column-vector callback inputs. Full gate is running; direct C lint checks are underway.
All direct MATLAB checks pass, including gcc, clang-tidy and cppcheck (clang-tidy emits only its system-header warning count). Added tests pass and diff whitespace is clean; no implementation defect found so far.
Confirmed task delta is within the 400-line limit excluding generated files. Rust workspace tests and no_std checks have passed so far; gate continues through feature and cross-target checks.
Rust feature, documentation and microcontroller checks passed; gate continues. Existing wrapper implementation needs no changes after review and expanded edge tests.
Gate passed C smoke (278 checks) and WebAssembly replay (67,254 bit comparisons, zero differences); now running Go checks. No task code changes beyond expanded MATLAB tests were needed.
Go staticcheck and golangci-lint report zero issues; race-detector tests are running. Waiting for the full gate completion marker before handing off.
Go race tests and benchmark smoke checks pass; cross-platform builds are next. The task remains ready pending the complete gate.
Cross-platform Go builds and 132 Python ctypes tests pass. The full gate is building the Python extension before Perl and final MATLAB checks.
Complete: tools/gate.sh exited 0 with final line GATE GREEN, including regenerated-file check, all MATLAB lint, MEX build and Octave tests. Nine shape/callback tests pass; expanded tests and required worker notes are the only new edits in this session.
