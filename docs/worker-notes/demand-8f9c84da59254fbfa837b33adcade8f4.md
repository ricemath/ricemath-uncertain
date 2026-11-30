I will add the wasm workspace crate and memory helpers within the assigned file set.
I will check the C header exports and smoke calls with a Node script.
I will run focused checks, the missing-link negative check, and tools/gate.sh.
I will preserve fixtures, dependencies, existing gate steps, and the task plan.
Added the crate, allocator tests, documentation, header-driven Node check, and optional gate step; the packet's U6 edit is truncated, so PLAN.md is preserved under the standing rule against plan changes.
Host allocator tests pass (3 tests, 0.00s); Cargo.lock adds only the local wasm package; missing-node check prints the required skip and returns 1. Node 22 and wasm target are installed.
Gate host workspace, no_std, alloc, rustdoc, and debug Monte Carlo checks passed; release and C/wasm steps are still running. Shell and Node syntax checks pass.
Negative re-export check tried once: removed pub use, rebuilt release wasm, and Node exited 1 naming all 48 missing C functions. Source restored in finally. Recorded here because launcher owns commits and git writes are prohibited.
Final: tools/gate.sh finished with gate: green, wasm step had no skip, and the restored build again passed all 48 exports and smoke calls. Implementation is finished; the requested PLAN.md U6 replacement is absent because task item 10 ends mid-word and standing rules prohibit changing the task plan. No git writes or publications performed.
