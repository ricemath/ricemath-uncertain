Go page was already written. Two doc tests failed: the example regex crossed the Install go block, and the link check read code spans.
Fixed both in go/docs_run_test.go and go/docs_test.go. Go tests and check_pages pass. Next: run the gate.
