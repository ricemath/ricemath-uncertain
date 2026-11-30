I will inspect the declared WebAssembly ABI and repository rules, then implement the ES module and declarations.
I will add the Node name and behavior check and connect it to the existing gate without changing its other steps.
I will verify the deliberate declaration mismatch, restore it, and run the focused checks and full gate.
The launcher owns commits; this note will record the mismatch result for its commit message.
Inspected the ABI, output/null/status rules, and existing gate; Node and wasm target are installed. Implemented symbol-owned handles, buffer cleanup, declarations, package metadata, gate integration, and documentation; next add and run the checker.
Added the Node checker for bidirectional names/statuses, required smoke calls, ownership/type/range/dimension edges, all three load forms, and every numeric method against the raw ABI. Focused build and checker are running offline.
Focused check initially exposed rounding in an extra covariance example; changed it to an exactly representable rank-one covariance, without adding tolerance. Package check and full wrapper check pass. Commit-message result: removed add(b: Uncertain) declaration once; checker exited 1 with “Uncertain: missing declaration add”; restored declaration immediately. Next run the full gate.
