# Exact numbers of the new functions (Rust)

The rule: an exact number is a fraction of two integers, never rounded decimal text.
`tools/check_exact_numbers.py` (run with `python3 -I`; `--self-test` checks its own cases) reads the
code (not comments, strings or character literals) of each file in `tools/exact_scope.txt`, up to
the line `#[cfg(test)]`. `tools/gate.sh` runs the self-test and then the check before the cargo steps.

## Files of the scope

- `src/line_scatter.rs` (added by UNCERTAIN-LINE-FITS-WITH-SCATTER-RS)
- `src/line_bayes.rs` (added by UNCERTAIN-LINE-FIT-WITH-UPPER-LIMITS-RS)

`src/rng.rs` is not in the scope: the generator moved there from `src/mc.rs`, it is not new code.
No other file of `src/` was added by those tasks, and no file that was in the library before got new functions.

## Changed literals

None. Each decimal literal of the two files was already exact in binary (`0.0`, `1.0`, `2.0`, `0.5`,
`4.0`, `8.0`) or a power of ten, except the two tolerances below. Fractions were already written as
divisions (`1.0 / v`, `r * r / v`). No result changed in the last bit.

## Marks

| File | Literal | Mark | Reason |
|---|---|---|---|
| `src/line_scatter.rs` | `1e-15` (`rel_tol`) | `exact-ok` | relative stop tolerance of the bisection in `line_scatter_at_chi2` |
| `src/line_scatter.rs` | `1e-9` (`newton_tol`) | `exact-ok` | convergence tolerance of the Newton steps in `fit_line_scatter_ml` |

Each tolerance moved to a named `let` so the mark sits on the line of the literal; the value is the same.

## Oracle

`tools/oracle/gen_line_scatter.py` and `gen_line_bayes.py` hold no exact number as rounded decimal
(the `eps_exact` text is a 50-digit mpmath result of a square root, a computed value). Nothing
changed there, so the fixtures are not made again and no test tolerance changed.

## New re-exports

None: `src/lib.rs` is unchanged, so no page section or `Not in this language:` line is needed.
