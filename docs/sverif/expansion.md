# SVERIF 3: expansion candidates after release 0.1

Scoped plan for functions after 0.1, written 2026-12-08. Docs only; no code is changed.
This crate is catalog shelf row MEAS-1.

Inputs. PLAN.md ("Scope", "Later, not in 0.1"), AGENTS.md, PROVENANCE.md, docs/sverif/dod.md,
the `pub use` lines of src/lib.rs and the `pub fn` lines of src/uncertain.rs. Upstream: the
PyPI source archive `uncertainties-3.2.4.tar.gz` (one download, it worked), licence in its
`PKG-INFO` ("License: Revised BSD License", read = direct). Only names, docstrings and the
`fixed_derivatives` table were read. The archive was not compared with commit 3045fe42 of
PROVENANCE.md; the first implementation row must do this check.
SKIPPED: JCGM 100:2008 and JCGM 101:2008 texts (not in the repository, not downloaded); every
JCGM locator below is `missing`. The repository has no `spec/` directory, so the draft specs in
`docs/sverif/proposed/` use the field set defined in the first draft (see "Spec form" below).

Routes, as in tools/oracle/ and docs/sverif/dod.md: O = mpmath 1.3.0 at 50 digits (derivatives
and quadratic forms), X = `uncertainties` 3.2.4 (Python package), P = property test in Rust
(an identity that holds for every input, no reference value). Tolerances go in the fixture
header (AGENTS.md 2.5), never in a test.

Size unit: rows of size m. "R" is the Rust row (function, spec, oracle generator, fixtures,
tests); "B" is the done-bar binding work (C `capi/`, wasm `wasm/`, Go `go/` and `go/cgo/`,
ctypes `python/pyrmathuncertain/`, pyo3 `python/pyo3/`), 1 row per surface, so B = 5 rows unless
grouped with other candidates of the same shape.

Citations: `uncertainties/<file>:<line>` in the 3.2.4 archive, read = direct.

## Candidates

| id | kind | name and Rust signature sketch | why a user wants it (source) | source and licence | route | size | needs |
|---|---|---|---|---|---|---|---|
| C1 | convenience | `correlated_values_norm(values: &[(f64, f64)], correlation: &[Vec<f64>]) -> Result<Vec<Uncertain>, UncertainError>` | Data sheets give std devs and a correlation matrix, not a covariance matrix (upstream `correlated_values_norm`, core.py:136). | uncertainties 3.2.4, BSD-3 | X, O | R 1, B 5 | none; reuses the Cholesky of `correlated_values` |
| C2 | convenience | `correlation_matrix(values: &[Uncertain]) -> Vec<Vec<f64>>` | The normalised form of `covariance_matrix`, the form users read (upstream `correlation_matrix`, core.py:214). | uncertainties 3.2.4, BSD-3 | X, O, P | R 1, B 5 (group with C1) | none |
| C3 | convenience | `Uncertain::std_score(&self, value: f64) -> Result<f64, UncertainError>` | "How many sigma from the nominal value" check of a measured value (upstream `std_score`, core.py:571). | uncertainties 3.2.4, BSD-3 | X, P | R 1, B 5 (group with C4) | none |
| C4 | convenience | `Uncertain::error_components(&self) -> impl Iterator<Item = (VarId, f64)>` | Uncertainty budget: which input contributes most (upstream `error_components`, core.py:467; upstream marks the method form deprecated). | uncertainties 3.2.4, BSD-3 | X, O | R 1, B 5 | decide method or free function (upstream deprecation text) |
| C5 | convenience | `Uncertain::log_of(&self, base: &Uncertain) -> Uncertain` | A logarithm whose base also has an uncertainty (upstream `log` has a derivative in the base, umath_core.py:205); 0.1 `log` takes an `f64` base. | uncertainties 3.2.4, BSD-3 | X, O | R 1, B 5 | name choice |
| C6 | convenience | `Uncertain::new_relative(nominal: f64, rel: f64)`, `rel_std_dev(&self) -> f64` | Instruments state relative uncertainty (frequent use; JCGM 100 relative standard uncertainty, locator missing). | JCGM 100:2008, free document | O, P | R 1, B 5 | JCGM text read for the definition at nominal 0 |
| C7 | convenience | `Uncertain::expanded_uncertainty(&self, k: f64) -> f64` | Reports give U = k u (frequent use; JCGM 100 expanded uncertainty, locator missing). Not upstream `expanded` (core.py:277), which is another thing. | JCGM 100:2008, free document | O, P | R 1, B 5 (group with C6) | JCGM text read; is k from a level of confidence in scope? |
| C8 | convenience | `nominal_values(&[Uncertain]) -> Vec<f64>`, `std_devs(&[Uncertain]) -> Vec<f64>`, `uarray(&[f64], &[f64]) -> Result<Vec<Uncertain>, UncertainError>` | Batch forms for slices (upstream unumpy `nominal_values` unumpy/core.py:91, `std_devs` :108, `uarray` :293). | uncertainties 3.2.4, BSD-3 | X, P | R 1, B 5 | check overlap with the 0.1 batch API |
| S1 | sibling | `fsum(values: &[Uncertain]) -> Uncertain`, `impl Sum for Uncertain` | Exact sum of many terms keeps correlations (upstream `fsum`, umath_core.py:306). | uncertainties 3.2.4, BSD-3 | X, O | R 1, B 5 | compensated sum algorithm source (libm has none) |
| S2 | sibling | `Uncertain::to_degrees(&self)`, `to_radians(&self)` | Angle unit change (upstream `degrees` umath_core.py:198, `radians` :209). | uncertainties 3.2.4, BSD-3 | X, O | R 1, B 5 (group with S3) | none |
| S3 | sibling | `Uncertain::copysign(&self, sign: f64) -> Uncertain` | Sign transfer as in `f64::copysign` (upstream `copysign`, umath_core.py:195). | uncertainties 3.2.4, BSD-3 | X, P | R 1, B 5 | derivative at 0 rule |
| S4 | sibling | `floor`, `ceil`, `trunc` returning `Uncertain` with zero derivative | Locally constant functions (upstream `locally_cst_funcs`, umath_core.py:73). | uncertainties 3.2.4, BSD-3 | X, P | R 1, B 5 (group with S3) | none |
| S5 | sibling | `modf(&self) -> (Uncertain, Uncertain)`, `frexp(&self) -> (Uncertain, i32)`, `ldexp(&self, i32)` | Float decomposition (upstream `modf` umath_core.py:337, `ldexp` :365, `frexp` :393). | uncertainties 3.2.4, BSD-3 | X, P | R 1, B 5 | low use; check demand |
| S6 | sibling | `impl FromStr for Uncertain`, `impl Display` with `1.23(4)` and `1.23+/-0.04` forms | Read and print values as people write them (upstream `ufloat_fromstr` core.py:954, `format_ufloat` formatting.py:629). | uncertainties 3.2.4, BSD-3 | X | R 3, B 5 | rounding rule research; `no_std` formatting design |
| S7 | sibling | `Uncertain::wrap(f: impl Fn(&[f64]) -> f64, args: &[Uncertain]) -> Uncertain` (numeric derivatives) | Use any `f64` function with uncertain inputs (upstream `wrap`, core.py:683). | uncertainties 3.2.4, BSD-3 | X, O | R 2, B 3 (no closure over wasm/Go easily) | step-size rule; callback design per binding |
| S8 | sibling | `impl Real for Uncertain` (trait of `ricemath-core`) | PLAN.md "Later, not in 0.1": every generic ricemath function then takes uncertain inputs. Reason given: needs catalog item F1. Still holds unless the vendored `num_core` already has the trait (not checked here). | catalog F1; PLAN.md | P, O | R 2, B 0 | ricemath-core F1; owner check of `num_core` |
| A1 | adjacent | `weighted_mean(values: &[Uncertain]) -> Uncertain` (inverse-variance) | Combining repeated measurements (textbook topic; source missing). Owner: this crate (MEAS-1). | paper or textbook, to find | O, P | R 1, B 5 | research: citable source; correlated inputs rule |
| A2 | adjacent | `type_a(readings: &[f64]) -> Uncertain` (mean, std dev of the mean) | Type A evaluation from n readings (JCGM 100, locator missing). Owner: this crate. | JCGM 100:2008, free document | O, P | R 1, B 5 | JCGM text read; degrees of freedom out or in? |
| A3 | adjacent | matrix inverse with uncertainty, `inv(&[Vec<Uncertain>])` | Upstream unumpy `inv_with_derivatives` (unumpy/core.py:482), `pinv` (:587). Owner: a linear-algebra catalog crate (owner check). | uncertainties 3.2.4, BSD-3 | X, O | R 3, B 5 | another crate; owner decision |
| A4 | adjacent | quantities with units carrying `Uncertain` | Plan source domain "meas-uncertainty-units" (PLAN.md status line). Owner: the units row of that domain (owner check). | plan repository | P | not sized here | another crate; `Real` trait (S8) first |

Data with its own source terms: none of the candidates needs a data table. The JCGM documents
are "free documents" in PROVENANCE.md; their reuse terms for quoted text need an owner check
before C6, C7 or A2 quote a definition.

## Spec form

No `spec/` directory exists, so each draft spec in `docs/sverif/proposed/` has these keys:
`id`, `status` (`proposed`), `kind`, `name`, `signature`, `summary`, `semantics` (list),
`errors`, `sources` (each with `source`, `locator`, `read`), `routes`, `tolerance`
(where it will be written), `cases` (classes of inputs, no values), `bindings`, `size`,
`open` (what must be decided). Values in cases are produced by generators only.

## Ranked list (best ratio of use to size first)

1. C2 `correlation_matrix` (docs/sverif/proposed/correlation_matrix.yaml): decide the value on the diagonal when a std dev is 0 (NaN or 1).
2. C1 `correlated_values_norm` (docs/sverif/proposed/correlated_values_norm.yaml): decide the input type (pairs or two slices) and the zero-std-dev rule of the upstream docstring.
3. C3 `std_score` (docs/sverif/proposed/std_score.yaml): decide error or NaN when the std dev is 0.
4. S2 `to_degrees` / `to_radians` (no draft yet; the next row drafts it after a re-read of the upstream file): decide the names (Rust `f64` style) and if `UncertainN` gets them too.
5. S1 `fsum` / `Sum` (no draft yet; algorithm source open): decide the summation algorithm and its source.
6. C5 `log_of` (no draft yet; name open): decide the method name next to `log(f64)`.
7. C4 `error_components`: decide method or free function.
8. S4 `floor` / `ceil` / `trunc`: decide if a zero derivative or an exact value is returned.
9. S3 `copysign`: decide the derivative rule at 0.
10. C8 slice forms: decide overlap with the 0.1 batch API.
11. C6 relative uncertainty: read JCGM 100 for the definition.
12. C7 expanded uncertainty: read JCGM 100; decide if a coverage probability input is in scope.
13. A2 Type A evaluation: read JCGM 100; decide on degrees of freedom.
14. A1 weighted mean: find a citable source with a free licence.
15. S8 `Real` trait: owner checks the state of catalog item F1 and `num_core`.
16. S7 `wrap`: decide the derivative step rule and the binding callback design.
17. S5 `modf` / `frexp` / `ldexp`: confirm user demand first.
18. S6 parse and display: research rounding rules; decide `no_std` formatting.
19. A3 matrix inverse: owner names the owning crate.
20. A4 units: owner names the owning crate; needs S8 first.
