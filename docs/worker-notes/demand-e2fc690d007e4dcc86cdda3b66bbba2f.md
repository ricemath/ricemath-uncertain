Implement the requested capi workspace member and opaque handle API within the listed paths.
Read repository rules and core panic/error behavior before writing the boundary.
Write boundary unit tests first, including null pointers, correlation preservation, and status text.
Run focused offline tests and tools/gate.sh; record validation and any limits here.
Wrote unit tests first; focused cargo test failed as expected because capi is absent from the base workspace. Core validation returns errors; floating-point division does not explicitly panic. Next add guarded helpers and exports.
