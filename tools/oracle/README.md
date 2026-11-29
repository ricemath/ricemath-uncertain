# Arithmetic oracles

These are manual, generator-only Python dependencies. The Rust library still depends
only on libm. Route X uses uncertainties 3.2.4 (BSD-3-Clause), with NumPy for
`correlated_values`. Route O uses mpmath 1.3.0 (BSD-3-Clause), with 50 decimal digits.
See PROVENANCE.md. The routes share input data only; they have separate evaluators
and neither calls the Rust crate.

From the repository root:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r tools/oracle/requirements.txt
.venv/bin/python tools/oracle/gen_cases_arith.py
.venv/bin/python tools/oracle/gen_route_x.py --date 2026-11-29
.venv/bin/python tools/oracle/gen_route_o.py --date 2026-11-29
nice -n 10 cargo test --offline -j 2 --test replay_arith -- --nocapture
nice -n 10 tools/gate.sh
```

Dependency installation is a manual preparation step requiring approved package
access. The gate and replay need neither Python nor network. Use `--date` to
reproduce a fixture header; otherwise generators use the current local date.
Generator schema version is 1. Each JSONL file begins with generator, version,
backend, precision, date, and tolerance_rel, followed by one answer per case ID.
Route O retains 50-digit strings; route X stores binary64 round-trip strings.

The case generator uses seed 20261129 and produces 2,048 cases with two or three
inputs. Covariance matrices are dyadic Gram matrices, including diagonal matrices
and positive/negative off-diagonal correlations. Expressions cover addition,
subtraction, multiplication, division, negation, scalar operands, repeated inputs,
exact cancellation, and composed expressions. Nominals keep all denominators
away from zero. Undefined arithmetic and invalid covariance matrices remain in
the core tests rather than finite-answer fixtures.

Each oracle returns partial derivatives with respect to the original inputs.
Route X evaluates once with correlated inputs for nominal and standard deviation,
and once with independent unit-deviation inputs to expose these partials.
The replay likewise checks correlated propagation and independent partials.
Route O uses `mpmath.diff` for each partial and computes the standard deviation
from the full covariance quadratic form. Neither oracle uses Cholesky code from
the Rust implementation.

Comparison rule for nonzero answers:
`abs(actual - expected) / abs(expected) <= tolerance_rel`. For expected zero,
use `abs(actual) <= tolerance_rel`, including canceled derivatives.
Tolerances are specified only in fixture headers: route O starts at 1e-13,
route X at 1e-12. Replay prints the largest scaled relative error across nominal,
standard deviation, and derivatives per route. Record these measurements in the
commit message. Header/count checks also require ordered IDs, finite answers,
nonnegative standard deviations, and the expected number of partial derivatives.
