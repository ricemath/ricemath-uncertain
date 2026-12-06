I will resolve the retained README merge conflict while preserving both language binding entries.
I will inspect the existing MATLAB documentation and package implementation against the task criteria.
I will run focused MATLAB tests and tools/gate.sh to verify the retained gate and linker findings.
I will keep changes within the task scope and leave git metadata to the launcher.
README conflict resolved with both binding entries; gate passed Clippy and the release C library build. Running focused documentation and package tests next.
The README diff against the merged base adds exactly the MATLAB binding bullet; focused Octave verification is running and the gate has passed the initial Rust tests.
Focused docs checks passed, including deliberate output mismatch detection. Package smoke test exposed a stale gateway loaded during INDEX creation; clearing it before package loading and rerunning.
Rust workspace doctests now pass (91 passed, zero failures), so the retained linker bus error has not reproduced. Investigating the package gateway lifetime before the installed-copy smoke call.
Clearing the build-time gateway alone did not fix the package smoke call; comparing direct MEX calls with installed wrappers to isolate the path/cache interaction.
Direct installed MEX calls also lose handles between calls; documentation/source-tree calls pass. Checking Octave package autoload metadata to fix packaging rather than changing the protected gateway.
Full gate stopped in Go race tests because /tmp hit a disk quota; Rust doctests and prior gate steps passed. Retrying gate with TMPDIR in the checkout target directory.
Package test now passes in 0.949 seconds after clearing the gateway after path verification, before creating installed handles. The full gate is rerunning with checkout-local temporary storage.
Gate rerun passed Go race tests and benchmarks with checkout-local TMPDIR. New command startup remains intermittently blocked by the shared temporary-directory quota.
Full gate rerun passed Go race tests, then stopped at Windows cross-build: installed Go toolchain is missing internal/runtime/syscall/windows and internal/syscall/windows packages. Running unchanged MATLAB gate section directly to finish task verification.
MATLAB generated-file check and all miss_hit style, lint and metric checks passed; gateway C lint and complete Octave replay are running.
Verification complete: unchanged MATLAB gate section exits 0, including generated check, miss_hit checks, gateway C lint, all Octave tests and replay (127 lines, zero differences). README merge preserves both bindings; full gate remains blocked by missing Windows standard-library packages in the host Go installation. No further code work remains.
