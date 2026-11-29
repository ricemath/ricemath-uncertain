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

## Math oracles (schema version 2)

Generate and inspect the math routes independently of any crate math functions:

```sh
.venv/bin/python tools/oracle/gen_cases_math.py
.venv/bin/python tools/oracle/gen_route_o_math.py --date 2026-11-29
.venv/bin/python tools/oracle/gen_route_x_math.py --date 2026-11-29
.venv/bin/python tools/oracle/compare_math_routes.py
nice -n 10 cargo test --offline -j 2 --test fixtures_math math_fixture_headers_and_counts
```

Math schema uses the arithmetic expression tree with function names as operations;
`function` identifies the function under test, and `composed` identifies arithmetic
wrapping a math result. `nominals` and `covariance` retain the arithmetic input
format. Each function has 80 regular cases, including 16 compositions with all four
arithmetic operations, plus endpoint probes. All numbers in answers are strings;
nonfinite spellings are exactly `"NaN"`, `"inf"`, and `"-inf"`.

Revision 3 of route X preserves **raw uncertainties 3.2.4 behavior**. A route X row has
`x_outcome: "values"` and its returned nominal, standard deviation and partials,
or `x_outcome: "raises"` with the exception class. Range-related exceptions on
extreme regular inputs are preserved too. Do not synthesize NaNs to make route X
match U4. Endpoint rows are flagged `undefined_derivative` as mathematical probes,
not assertions about the package: sqrt(0), abs(0), asin(±1), acos(±1), ln(0),
ln_1p(-1), acosh(1), atanh(±1), cbrt(0), hypot(0,0), atan2(0,0).
The logarithmic and atanh endpoints raise ValueError in route X; abs(0) has a
finite package derivative. The measured endpoint table is in docs/oracle-math.md.

Route O records `o_outcome: "values"` only on differentiable cases, using
50-digit mpmath differentiation and the covariance quadratic form. At flagged
endpoints with a finite nominal it records `o_outcome: "undefined_derivative"`
and that nominal, with no derivative claim. A nonfinite nominal instead has
`o_outcome: "nonfinite_nominal"`; an exception has `o_outcome: "raises"`.
These outcome rows preserve case alignment but are excluded from derivative
replay comparisons. Route X endpoint rows must also be excluded from crate-vs-X
replay even when the package gives finite derivatives. U4 is a crate rule;
`tests/u4_endpoints.rs` belongs to a later implementation row, not these fixtures.

Header `tolerance_rel_by_function` overrides the default for that function only.
The comparison uses the arithmetic rule (relative to the expected nonzero value,
absolute for expected zero), ignores nonfinite pairs, and reports sample counts.
Route X version 3 records `comparison` as abs(O-X)/abs(X), absolute when X is zero.
Each row has `x_skip`, an object from component names to closed reason codes:
`tiny_value`, `saturated_zero`, `numerical_derivative_near_pole`. Nominal is never
skipped; no more than 10 percent of regular rows of a function may contain skips.
Only unskipped components determine X overrides: ten times the largest error
when that product exceeds 1e-12, capped at 1e-9 (exceeding it aborts generation).
Unexplained candidates also abort, naming the case, component and both values.
See docs/oracle-math.md for the exact rules and replay contract. Route O is version 2;
route O overrides are 8 times the maximum finite Python math/O nominal error above
1.25e-14. Python math measurements compare the function itself before any surrounding arithmetic.
Neither threshold is a library implementation measurement. See the measured table
and formula inventory in docs/oracle-math.md. The X generator computes its own
fresh O reference for measurement; O never imports or executes route X. The route
evaluators share only the generated case list, not an evaluator or derivatives.

To verify two identical regenerations and refresh the report:

```sh
.venv/bin/python tools/oracle/verify_math_oracles.py
.venv/bin/python tools/oracle/write_math_report.py
```
