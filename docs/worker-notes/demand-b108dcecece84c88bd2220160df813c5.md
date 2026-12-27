Starting this run by checking the repository plan, packet scope, and retained review finding.
I will inspect the source package script, workflow calls, and focused tests at the declared base.
I will restore any out-of-scope change only if the task does not need it, then run focused checks.
- 2026-12-27T06:26:15Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-b108dcecece84c88bd2220160df813c5.md.
Ported wrapper success, failure-restoration, and workflow checks into tests/python_sdist.test.mjs.
Added the focused Node test to tools/gate.sh and restored the out-of-scope workflow test file to base.
Next I am running the focused Node test and checking the resulting scoped diff.
Focused Node coverage now includes success, failure-trap restoration, and direct workflow invocation checks; all passed.
Shell syntax checks passed for the wrapper and gate. The full gate remains for the factory because this run explicitly forbids it.
Final check: 144 Node tests pass, including the three sdist cases; wrapper and gate shell syntax pass.
Stopped with the full gate deferred as required by the session budget; the factory will run it on this head.
