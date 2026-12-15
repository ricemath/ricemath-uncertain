I will inspect the Ada math port and its existing tests.
I will reduce the reported line count through reuse while preserving public behavior.
I will keep changes within the Ada task and run focused checks plus tools/gate.sh.
The replay was skipping without AUnit although its standalone probe does not use it; removed that unnecessary prerequisite before consolidation.
The standalone replay passed 2,494 rows per route and 2,362 f32 rows. A trial moving composition to JavaScript added complexity, so I restored the Ada composition path and will consolidate the checks instead.
The first consolidation derives dispatch from public declarations and shares boundary predicates; focused replay remains the regression check. The remaining reduction must preserve independent digamma and geometry tests.
