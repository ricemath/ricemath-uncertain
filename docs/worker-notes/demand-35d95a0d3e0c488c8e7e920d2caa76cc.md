Implement the Python derivative binding and power operators within the assigned package files.
Read repository scope, provenance, and gate requirements before changing code.
Add the requested focused tests first and verify that the current implementation fails them.
Run focused checks and the project gate; record results and any blockers here.
Added focused tests first; initial collection requires building the absent C shared library. Native derivative ABI is already declared. Route O has explicit nonfinite/undefined outcomes without derivative arrays; tests will distinguish these from numeric derivative cases.
