Implement the requested capi workspace member and opaque handle API within the listed paths.
Read repository rules and core panic/error behavior before writing the boundary.
Write boundary unit tests first, including null pointers, correlation preservation, and status text.
Run focused offline tests and tools/gate.sh; record validation and any limits here.
Wrote unit tests first; focused cargo test failed as expected because capi is absent from the base workspace. Core validation returns errors; floating-point division does not explicitly panic. Next add guarded helpers and exports.
Added manifest, guarded unary/binary boundary helpers and all requested exports. Offline build generated only the capi lockfile block; all six initial unit tests passed in under a second. Next exercise panic/error helpers and run the gate.
All eight C API tests pass, including analytic checks, nonfinite inputs, no-write errors, and panic payload handling. Gate has passed workspace clippy/tests and report comparison; feature and target checks are still running.
Gate reached gate: green (thumb target unavailable and skipped by the gate; wasm target passed). Final review added scalar-argument support to the unary macro for the planned log/powf/powi boundary shape; rechecking the gate after this change.
Core panic finding for the eventual commit message: no explicit input-domain panic in these operations; invalid deviations and exhausted VarIds return errors, floating-point division yields IEEE values, Vec capacity overflow can panic, and allocation failure aborts. All core calls are guarded.
Final verification: gate: green after the macro update; eight C API tests pass. Exact manifest, U6 and lockfile changes verified against the original head; src/, tests/ and tools/ unchanged. Thumb target was skipped because it is not installed; wasm passed. No git writes, push or publish performed; work is complete.
