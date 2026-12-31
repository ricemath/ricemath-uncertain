SVERIF definitions of done, written from the inputs only, 2026-12-08, base 01926ff5

Input limits. The repository has no `spec/` directory, so the scope is PLAN.md (sections "Scope",
"Design points", "Rows"), AGENTS.md, PROVENANCE.md and the public signatures. No spec states a
tolerance; by AGENTS.md 2.5 tolerances live in fixture header lines, which this row did not read
(tests/ is out of bounds), so every tolerance below is "the tolerance in the header of the named
fixture". SKIPPED: upstream source `uncertainties` 3.2.4 (the package is not installed on the
machine and the run did not download it); its public names are therefore not listed here, and
D1.9 gives SVERIF-2 the check to do once a copy is present. SKIPPED: the JCGM 100 and JCGM 101
texts (not in the repository); no clause numbers are cited below. Signatures were read with line
filters only. Disclosure: one Go signature filter (`grep '^func [A-Z]' go/*.go`) also printed the
names (not the bodies) of Go test, example and fuzz functions; no statement below uses them.
Locators "PLAN.md Scope", "PLAN.md U1" and so on name the bullet or design-point row of PLAN.md.

| id | statement | input | check by SVERIF-2 |
|---|---|---|---|
| D1.1 | `src/lib.rs` re-exports `Uncertain`, `UncertainError`, `VarId`, `correlated_values`, `correlation`, `covariance`, `covariance_matrix`, `erf`, `erfc`, `gamma` under feature `alloc`. | src/lib.rs:14-17 | `cargo doc` item list or `grep -n 'pub use' src/lib.rs` |
| D1.2 | `McResult` and `monte_carlo` are exported under feature `mc` (JCGM 101 mode). | PLAN.md Scope bullet 4; src/lib.rs:21 | `cargo build --features mc` and item list |
| D1.3 | `UncertainN<T, N>` is exported without `alloc` and compiles for `T = f32` and `T = f64`. | PLAN.md Scope bullet 5; UNC-5; src/lib.rs:27 | build a doc example with both types under `--no-default-features` |
| D1.4 | `Uncertain` has `new`, `exact`, `nominal`, `std_dev`, `variance`, `derivatives`, and the operators `+ - * /` and unary `-` with `Uncertain` and `f64` on either side. | PLAN.md UNC-1; src/uncertain.rs:94-259 | compile a probe that uses each operator form |
| D1.5 | `Uncertain` has the 22 unary math methods `exp exp2 exp_m1 ln ln_1p log10 log2 sqrt cbrt sin cos tan asin acos atan sinh cosh tanh asinh acosh atanh abs`, the binary `log(f64) powi(i32) powf(f64) pow atan2 hypot`, and the free `erf erfc gamma`. | PLAN.md Scope bullet 3; UNC-3; src/uncertain.rs:288-1642 | compile probe; count names = 31 |
| D1.6 | `UncertainN` has `input`, `exact`, `correlated`, `nominal`, `derivatives`, `std_dev`, `variance`, `covariance`, `correlation`, `log powi powf pow atan2 hypot`, and the same 22 unary methods as D1.5. | UNC-5; src/fixed.rs:46-509 | compile probe for f32 and f64; name diff against D1.5 is empty |
| D1.7 | The batch API `add_batch sub_batch mul_batch div_batch covariance_batch variance_batch batch_kernel BATCH_CHUNK BatchError` exists; `NumericError` exists under `alloc`; `VERSION` equals the Cargo package version. | src/lib.rs:24,33,45-47 | item list; `VERSION == env!("CARGO_PKG_VERSION")` |
| D1.8 | The scope has no `Real` trait implementation and no Python package of its own repository in 0.1; their absence is not a finding. | PLAN.md "Later, not in 0.1" | read |
| D1.9 | Each public function of upstream `uncertainties` 3.2.4 (`uncertainties.__all__` and `uncertainties.umath.__all__`) is either one of the names in D1.4-D1.7 or listed as not in 0.1; any name in neither is listed in the SVERIF-2 report. | PROVENANCE.md row 1; PLAN.md Scope bullet 1 | with a copy of the pinned tag: print both `__all__` lists, diff against D1.4-D1.7 |
| D1.10 | No `todo!`, `unimplemented!`, `unreachable!("stub")` or "not implemented" error text remains in src/, capi/src/, wasm/src/, python/pyo3/src/. | task class D1 | `grep -rn 'todo!\|unimplemented!\|not implemented' src capi/src wasm/src python/pyo3/src` is empty |
| D1.11 | No document under docs/ or README.md marks a 0.1 item as `status: planned` or "not yet". | task class D1 | `grep -rni 'status: planned\|not yet implemented' docs README.md` is empty |
| D1.12 | The library depends only on `libm` (and the vendored `num_core`); no other normal dependency. | AGENTS.md 1.4 | `cargo tree -e normal --depth 1` |
| D1.13 | The core crate builds `no_std` without default features and for `thumbv7em-none-eabihf`. | PLAN.md Scope bullet 5; UNC-5 | `cargo build --no-default-features --target thumbv7em-none-eabihf` |
| D1.14 | The core crate keeps `forbid(unsafe_code)` in the default build; unsafe appears only in `src/simd/` under feature `simd`, each block with `// SAFETY:`. | AGENTS.md 4.2; PLAN.md U6 | `grep -n 'forbid(unsafe_code)' src/lib.rs`; `grep -rn 'unsafe' src --include=*.rs` outside src/simd is empty |
| D2.1 | For each fixture-free input point drawn by SVERIF-2, `x + y`, `x - y`, `x * y`, `x / y`, `-x` (both `Uncertain` and `f64` operands) give nominal and std dev equal to route O (mpmath, 50 digits) within the tolerance of the `arith_o.jsonl` header. | PLAN.md UNC-2; AGENTS.md 2.3 | fresh points through `tools/oracle/gen_route_o.py`, compare |
| D2.2 | Same as D2.1 against route X (`uncertainties` 3.2.4) within the `arith_x.jsonl` header tolerance. | PLAN.md UNC-2 | fresh points through the route X generator |
| D2.3 | Each of the 31 functions of D1.5 gives, at fresh points inside its domain, nominal equal to the `libm` value bit for bit and derivative equal to route O within the `math_o.jsonl` header tolerance. | PLAN.md Scope bullet 3; U5; UNC-3 | `tools/oracle/gen_route_o_math.py` with new seeds; nominal compared to `libm` call |
| D2.4 | Each of the 31 functions agrees with route X (`uncertainties.umath`) at the same fresh points within the `math_x.jsonl` header tolerance, for every function route X has. | PLAN.md UNC-3 | `tools/oracle/compare_math_routes.py` on fresh points |
| D2.5 | `std_dev` equals sqrt of sum over inputs of (derivative * input std dev)^2 when no inputs are correlated. | PLAN.md U3 | property: recompute from `derivatives()` and input std devs, relative error <= 4 ulp |
| D2.6 | With correlated inputs, `variance(f) = J C J^T` where J is the derivative vector and C the input covariance. | PLAN.md U3 | recompute with route O quadratic form (`gen_propagation.py`, fresh matrix) |
| D2.7 | `covariance(a, b)` equals the route O quadratic form `J_a C J_b^T` within the `propagation.json` header tolerance. | PLAN.md Scope bullet 2 | fresh case through `tools/oracle/gen_propagation.py` |
| D2.8 | `correlation(a, b) = covariance(a, b) / (std_dev(a) std_dev(b))`. | PLAN.md Scope bullet 2 | property at 1000 seeded pairs, rel. error <= 4 ulp |
| D2.9 | `covariance_matrix(v)[i][j] == covariance(v[i], v[j])` for all i, j. | PLAN.md Scope bullet 2 | property, bit equality |
| D2.10 | `correlated_values(nominals, cov)` returns values whose `covariance_matrix` equals `cov` within the `propagation.json` header tolerance, and whose nominals equal `nominals` exactly. | PLAN.md Scope bullet 2; UNC-1 (Cholesky) | fresh SPD matrices n = 1..6 |
| D2.11 | `UncertainN<f64, N>` gives the same nominal, std dev and covariance as `Uncertain` for the same expression on the same inputs (within 4 ulp). | PLAN.md UNC-5 | property over the D1.5 function list |
| D2.12 | `monte_carlo` with a linear `f` gives `mean` and `std_dev` within 3 standard errors of the linear result for 10^5 samples. | PLAN.md Scope bullet 4 | run with seed s, compare to `Uncertain` result |
| D2.13 | `monte_carlo` low/high are the 2.5 % and 97.5 % sample quantiles (95 % coverage interval of JCGM 101) of the computed samples. | PLAN.md Scope bullet 4; PROVENANCE.md JCGM 101 | for f(x)=x with a known normal input, low/high within 3 standard errors of the normal 2.5 % and 97.5 % quantiles computed with mpmath at run time (no typed value) |
| D2.14 | `McResult::agrees_with(linear, rel_tol)` is true exactly when mean and std dev agree with `linear` within `rel_tol`. | src/mc.rs:64 | two cases: one inside, one outside `rel_tol` |
| D2.15 | The batch functions give element by element the same bits as the scalar `UncertainN` operations. | src/lib.rs:45-47 | property over 10^4 seeded elements, with and without `simd` |
| D2.16 | f32 results of `UncertainN<f32, N>` agree with the f64 result rounded to f32 within the f32 tolerance of the fixture header. | PLAN.md Scope bullet 5 | compare f32 vs f64 runs at fresh points |
| D3.1 | `Uncertain::new` with negative (including negative infinity) or NaN std dev returns `Err(InvalidStdDev)`; std dev 0, `-0.0` and positive infinity are accepted (doc of `new`, SVERIF F1). | UncertainError variants (src/uncertain.rs:19-31); doc of `Uncertain::new` | four calls |
| D3.2 | `correlated_values` returns `DimensionMismatch` when `cov` is not n x n. | UncertainError | call with 2 nominals and 3x3 cov, and a ragged row |
| D3.3 | `correlated_values` returns `NonFiniteCovariance` for a NaN or infinite entry, `NotSymmetric` for an asymmetric matrix, `NotPositiveSemidefinite` for a matrix with a negative eigenvalue. | UncertainError | three calls |
| D3.4 | `VarIdExhausted` is reachable: the variant is returned, not a panic or wrap, when the counter is at its maximum. | PLAN.md U1; UncertainError | read the counter path, or a test hook that sets the counter |
| D3.5 | Each `NumericError` variant (`StepRequired`, `InvalidStep`, `NonFiniteResult`) and `BatchError::LengthMismatch` is reachable from a public call. | src/numeric.rs:16-29; src/batch.rs:16-18 | one call each |
| D3.6 | A derivative that is undefined gives NaN std dev while the nominal stays the `libm` value: `sqrt(0)`, `ln(0)`, `asin(+-1)`, `acos(+-1)`, `acosh(1)`, `atanh(+-1)`, `abs(0)`, `cbrt(0)`, `log10(0)`, `log2(0)`, `powf(0, p<1)`. | PLAN.md U4 | each call with std dev 0.1: nominal bits == libm; std dev is NaN |
| D3.7 | An exact value (std dev 0) whose derivative is undefined has std dev NaN or 0 as `uncertainties` 3.2.4 gives it (route X decides). | PLAN.md U4 | route X on the D3.6 points with std dev 0 |
| D3.8 | Each of the 31 functions with nominal NaN returns nominal NaN and no panic. | task class D3 | loop over list |
| D3.9 | Each of the 31 functions at +inf, -inf, 0, -0, the smallest subnormal and `f64::MAX` returns the `libm` nominal and does not panic. | task class D3 | loop over list x 6 points |
| D3.10 | Out-of-domain inputs (`ln(-1)`, `sqrt(-1)`, `asin(2)`, `acosh(0.5)`, `atanh(2)`) give nominal NaN and std dev NaN. | PLAN.md U4 | five calls |
| D3.11 | `x / y` with `y` nominal 0 gives the `f64` nominal (inf or NaN) and no panic. | PLAN.md U4 | call |
| D3.12 | `UncertainN<f32,_>` overflows to inf where f64 is finite (`exp(89)`), and std dev is inf or NaN, not a panic. | task class D3 | call f32 and f64 |
| D3.13 | `UncertainN::input` with index >= N, negative or NaN std dev returns `None`; `correlated` with a non-SPD or non-finite matrix returns `None`. | src/fixed.rs:76,140 | four calls |
| D3.14 | `monte_carlo` with `samples` 0 or 1 returns NaN fields (or the documented value) and no panic; with an `f` that returns NaN the result is NaN or documented. | src/mc.rs:110-118 | three calls |
| D3.15 | `gamma` at 0 and negative integers gives the `libm` nominal and NaN or inf derivative, no panic. | src/uncertain.rs:1642 | calls at 0, -1, -2 |
| D3.16 | `powi(x, 0)` gives nominal 1 and std dev 0; `powi` at `i32::MIN` does not panic. | src/uncertain.rs:967 | two calls |
| D3.17 | `hypot` at (0, 0) gives nominal 0 and NaN std dev or the route X value; `atan2` at (0, 0) gives the `libm` nominal. | PLAN.md U4 | two calls |
| D4.1 | `x - x` has std dev exactly 0 for any input `x`. | PLAN.md Scope bullet 1 | property, 1000 seeds |
| D4.2 | `x / x` has std dev 0 and nominal 1 for nonzero finite `x`. | PLAN.md Scope bullet 1 | property |
| D4.3 | `x + x` has std dev exactly 2 std dev(x); `2.0 * x` equals `x + x` bit for bit. | PLAN.md Scope bullet 1 | property |
| D4.4 | For independent inputs `x, y`: `covariance(x, y) == 0` and `correlation(x, y) == 0`. | PLAN.md U2/U3 | property |
| D4.5 | `covariance(a, b) == covariance(b, a)` and `covariance(a, a) == variance(a)`. | PLAN.md Scope bullet 2 | property, bit equality |
| D4.6 | `correlation` lies in [-1, 1] (+4 ulp) and `correlation(a, a) == 1` for std dev > 0. | PLAN.md Scope bullet 2 | property |
| D4.7 | The covariance matrix is symmetric and positive semidefinite (Cholesky with 1e-12 relative pivot slack succeeds). | PLAN.md Scope bullet 2 | property |
| D4.8 | `variance == std_dev^2` within 2 ulp. | PLAN.md U3 | property |
| D4.9 | `exact(v)` has std dev 0 and no derivatives; arithmetic with an exact value adds no input. | PLAN.md U2 | `derivatives().len()` |
| D4.10 | `derivatives()` of a value is sorted by `VarId` with no duplicate id. | PLAN.md U2 | property |
| D4.11 | Each `new` call gets a fresh `VarId`, also from many threads at once (no duplicate in 8 x 10^4 calls). | PLAN.md U1 | threaded property |
| D4.12 | Identities on std dev within 8 ulp, except `tanh = sinh/cosh` within 24 ulp (measured worst case 23.4 ulp at 500 seeded points, seed 412): `exp(ln x)`, `sin^2 + cos^2` (std dev 0), `cosh^2 - sinh^2` (std dev 0), `tanh = sinh/cosh`, `erf + erfc` (std dev 0). | field identities | property at seeded points |
| D4.13 | Linear invariance: `a*x + b` has std dev `abs(a)` std dev(x) for f64 `a, b`. | PLAN.md U3 | property |
| D4.14 | Round trip: `correlated_values(n, covariance_matrix(v))` reproduces `covariance_matrix(v)` within the propagation tolerance. | PLAN.md Scope bullet 2 | property |
| D4.15 | `monte_carlo` is deterministic: the same inputs, `f`, samples and seed give bit-identical `McResult` on every platform. | PLAN.md UNC-4; U5 | run twice, and on x86_64 vs aarch64 or wasm |
| D4.16 | Results are bit-identical across targets (all transcendental math through `libm`). | PLAN.md U5; AGENTS.md 4.2 | hash of outputs on a fixed point set, native vs wasm |
| D4.17 | MC std dev converges to the linear std dev as input std dev -> 0 for a smooth `f` (ratio within 1 +- 0.02 at std dev 1e-6). | PLAN.md Scope bullet 4 | run |
| D4.18 | No global state other than the VarId counter: results do not depend on call order. | PLAN.md U6 | compute a set in two orders, compare bits |
| D5.1 | C header `capi/include/ricemath_uncertain.h` declares `rm_uncertain_new exact clone free nominal std_dev variance derivative add sub mul div neg`. | header | `grep -n` each name |
| D5.2 | The C header declares the math functions `abs acos acosh asin asinh atan atan2 atanh cbrt cos cosh erf erfc exp exp2 exp_m1 gamma hypot ln ln_1p log log10 log2 pow powf powi sin sinh sqrt tan tanh` (31, same set as D1.5). | header; D1.5 | name diff is empty |
| D5.3 | The C header declares `covariance correlation covariance_matrix correlated_values monte_carlo (rm_uncertain_mc_fn) status_name version`. | header | `grep -n` |
| D5.4 | C status codes map each `UncertainError` variant: `INVALID_STD_DEV 1, DIMENSION_MISMATCH 2, NON_FINITE_COVARIANCE 3, NOT_SYMMETRIC 4, NOT_POSITIVE_SEMIDEFINITE 8, VAR_ID_EXHAUSTED 9`, plus `NULL_POINTER 5, PANIC 6, UNKNOWN_ERROR 7, NOT_AN_INPUT 10`; `rm_uncertain_status_name` names each. | header lines 34-44 | C probe triggers 1-5, 8, 10 and prints names |
| D5.5 | The C library replays `arith_*.jsonl` and `math_*.jsonl` within the header tolerances, and a null pointer argument returns `NULL_POINTER`, not a crash. | PLAN.md UNCERTAIN-C-LIBRARY | gate C replay step; probe with NULL |
| D5.6 | wasm/JS `Uncertain` exposes `nominal stdDev variance clone free neg add sub mul div pow atan2 hypot log powf powi`, the 22 unary methods of D1.5 in camelCase, and `erf erfc gamma`. | wasm/js/uncertain.d.ts:4-45 | d.ts name diff against D1.5 |
| D5.7 | The wasm module exposes `create exact correlatedValues covariance correlation covarianceMatrix monteCarlo statusName version`, and `UncertainError` carries status and name from `STATUS` for each C code. | wasm/js/uncertain.d.ts:47-88 | Node probe triggers each error |
| D5.8 | wasm replays the fixtures under Node within the header tolerances. | PLAN.md UNCERTAIN-WASM | gate Node replay step |
| D5.9 | Go pure (`go/`) exposes `New Exact Nominal StdDev Variance Derivatives Add Sub Mul Div Neg AddFloat SubFloat MulFloat DivFloat`, the 31 math functions of D1.5 (`Erf Erfc Gamma` as functions), `Covariance Correlation CovarianceMatrix CorrelatedValues MonteCarlo AgreesWith`, `InputN ExactN CorrelatedN`, and the six batch functions. | `grep '^func [A-Z]' go/*.go` | name diff |
| D5.10 | Go pure maps the six `UncertainError` variants to `ErrInvalidStdDev ErrDimensionMismatch ErrNonFiniteCovariance ErrNotSymmetric ErrNotPositiveSemidefinite ErrVarIDExhausted`, and batch mismatch to `LengthMismatchError`. | go/errors.go | `errors.Is` probe for each |
| D5.11 | Go pure replays the arith, math and fixed fixtures within header tolerances using only the standard library (`go.mod` has no `require`). | AGENTS.md 4.7 | `go test ./...` in go/; `grep require go/go.mod` empty |
| D5.12 | Go cgo (`go/cgo/`) exposes `New Exact Covariance Correlation Erf Erfc Gamma CorrelatedValues CovarianceMatrix MonteCarlo Version` and the `Value` methods for the 31 math functions and arithmetic, and maps each C status to a Go error. | go/cgo/*.go signatures | name diff; probe for each status |
| D5.13 | Python ctypes `pyrmathuncertain` exposes `Uncertain` (constructor, `exact nominal std_dev variance copy derivative`, the operators incl. reflected and `**`, 31 math functions), `covariance correlation covariance_matrix correlated_values erf erfc gamma monte_carlo McResult`. | python/pyrmathuncertain/__init__.pyi | `dir()` diff against stub and D1.5 |
| D5.14 | Python ctypes maps the C codes to `InexactIntegerError InvalidStdDevError DimensionMismatchError NonFiniteCovarianceError NotSymmetricError NotPositiveSemidefiniteError VarIdExhaustedError NotAnInputError` (subclasses of `UncertainError`) and a missing library to `LibraryNotFoundError`. | __init__.pyi:7-20 | trigger each |
| D5.15 | pyo3 exposes the same names as D5.13 plus `batch_kernel` and the batch functions, and maps each core error variant to the same exception class names, plus `LengthMismatchError`. | python/pyo3/src signatures | name diff between the two Python modules is only the batch names |
| D5.16 | Both Python modules replay the arith and math fixtures within header tolerances. | plans 13 and 41 (task text) | run the replay of each module |
| D5.17 | Every binding gives the same bits as Rust for the 31 functions at 100 fresh seeded points. | PLAN.md U5 | cross-binding hash compare |
| D6.1 | Every public item of src/lib.rs has a doc comment that states units (or "dimensionless, same unit as input"), valid range and a citation with source, locator and `read`. | AGENTS.md 3.1 | `cargo doc`; `#![deny(missing_docs)]`; read each item |
| D6.2 | No citation locator in docs names an equation, page or clause that the author did not read; unknown locators read `missing`. | AGENTS.md 3.2 | read each citation |
| D6.3 | Each public function's doc says which f32 rule applies (f64 then round once, or the caller's type). | owner decision D45 (task text) | grep each doc for the rule sentence |
| D6.4 | Each public function has at least one doc example that compiles and runs. | task class D6 | `cargo test --doc --all-features` |
| D6.5 | Each doc of a function in D3.6 states the NaN-uncertainty behaviour at the undefined point. | PLAN.md U4 | read |
| D6.6 | docs/c-api.md and docs/wasm.md name every C and wasm function of D5.1-D5.7. | PLAN.md C and WASM rows | name diff |
| D6.7 | README and docs state the relation to `uncertainties` 3.2.4 and JCGM 101 with the pinned versions of PROVENANCE.md. | PROVENANCE.md | read |
| D7.1 | Each fixture in tests/fixtures/ starts with a header line naming generator, version, precision and date. | AGENTS.md 2.4 | `head -1` of each fixture |
| D7.2 | Each fixture is reproduced bit for bit by rerunning its generator in tools/oracle/ with the header seed. | AGENTS.md 2.1 | regenerate to a temp dir, `cmp` |
| D7.3 | No generator in tools/oracle/ imports or calls the crate or its bindings. | AGENTS.md 2.3 | `grep -n 'ricemath\|pyrmathuncertain\|cargo' tools/oracle/*.py` empty |
| D7.4 | No test tolerance literal is wider than the fixture header tolerance; tolerances are read from headers, not typed in test code. | AGENTS.md 2.5 | grep tests for float tolerance literals, compare |
| D7.5 | No test is `#[ignore]`d, `t.Skip`ped or `skip`ped without a reason string. | task class D7 | `grep -rn '#\[ignore\]\|t.Skip\|pytest.mark.skip' tests go python capi` each with reason |
| D7.6 | Every public function has tests against at least two routes of different kinds (route O and route X, or route O and a property). | AGENTS.md 4.3 | map tests to the D1.5 list |
| D7.7 | `tools/gate.sh` ends with `GATE GREEN` and runs cargo offline, clippy with warnings as errors and rustfmt check. | AGENTS.md 4.1, 4.4 | run gate; read its steps |
| D7.8 | `cargo deny check licenses` passes and no dependency has a GPL, LGPL, AGPL or CeCILL licence. | AGENTS.md 1.2-1.4 | run |
| D7.9 | Each mathematical function has a fixture row in both `math_o.jsonl` and `math_x.jsonl` (route X where upstream has the function). | PLAN.md UNC-3 | count names in each fixture |
