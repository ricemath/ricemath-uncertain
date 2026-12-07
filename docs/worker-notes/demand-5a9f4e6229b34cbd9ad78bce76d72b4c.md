I will inspect the repository plan and the lint walk to locate exception counting and attribute checks.
I will exclude vendor/generated from the lint inventory and add a focused regression check within the allowed paths.
I will inspect gate walkers for Python lint scope, then run focused checks and tools/gate.sh if prerequisites permit.
This keeps the generated vendor snapshot out of lint bookkeeping while preserving other project checks.
