I will inspect the Ada math port and its existing tests.
I will reduce the reported line count through reuse while preserving public behavior.
I will keep changes within the Ada task and run focused checks plus tools/gate.sh.
The replay was skipping without AUnit although its standalone probe does not use it; removed that unnecessary prerequisite before consolidation.
