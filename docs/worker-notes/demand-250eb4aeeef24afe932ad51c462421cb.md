Start: Go sites in format/fit/line_bayes/tests done by prior commit. Now: go/combine.go nolintlint, line_scatter.go/test, then JS, then Python files.
gen_combine.py ruff clean, baseline entry removed, go/combine.go nolint removed. Next: gen_format.py, then others.
gen_format.py clean. Next gen_line_scatter.py
gen_line_scatter.py clean. Next gen_line_bayes, check_exact_numbers
gen_line_bayes.py clean. Next check_exact_numbers.py, then gate
check_exact_numbers.py clean; all Python baseline entries removed. Running lint check + gate
reverted combine.go nolint (still used under repo config). running gate
