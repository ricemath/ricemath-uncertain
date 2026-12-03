I will inspect the gate and existing CI configuration within the assigned scope.
I will make missing gate tools and Rust targets fail clearly and align existing CI with the gate.
I will verify missing-prerequisite behavior and run the declared project gate.
Changes will stay in the gate/workflow paths, plus this required worker record.
Inspection found optional paths across Rust, C, JavaScript, Go and Python; both workflows already invoke the gate. This checkout lacks cross targets, so the strict gate should diagnose that environment gap rather than report success.
