Plan: the merge of dev-003 added rm_uncertain_exact_i64 to the C header; the random check now draws 51 functions (102 cases at count 2), the test expected 50/100.
Action: update the expected count in tests/random_inputs.mjs. The library is not built here, so the test was not run.
Done: test regex changed to 102 cases, 51 functions.
