I will add the wasm workspace crate and memory helpers within the assigned file set.
I will check the C header exports and smoke calls with a Node script.
I will run focused checks, the missing-link negative check, and tools/gate.sh.
I will preserve fixtures, dependencies, existing gate steps, and the task plan.
Added the crate, allocator tests, documentation, header-driven Node check, and optional gate step; the packet's U6 edit is truncated, so PLAN.md is preserved under the standing rule against plan changes.
Host allocator tests pass (3 tests, 0.00s); Cargo.lock adds only the local wasm package; missing-node check prints the required skip and returns 1. Node 22 and wasm target are installed.
Gate host workspace, no_std, alloc, rustdoc, and debug Monte Carlo checks passed; release and C/wasm steps are still running. Shell and Node syntax checks pass.
