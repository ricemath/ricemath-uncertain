# Release notes

## Unreleased

<!-- parts -->
- Forms with uncertainty: the seven functions `fit::line_predict`, `line_scatter::line_chi2`, `line_scatter::line_ln_likelihood`, `line_scatter::line_scatter_at_chi2`, `ratio::ratio_interval`, `ratio::ratio_interval_of` and `ratio::ratio_interval_of_n` get a written reason in `docs/number-forms-reasons.tsv` (no `_u` form has a meaning for them); no function changes.

- MATLAB package test: uninstall the package from the local Octave list, including when tests run as root.

- Ada math replay: the generated offline Cargo probe reuses the repository lock file, including yanked dependency versions.

- GitHub gate check runs with corrected tool versions in the updated shared image.

- Excel tests: the test "Given missing optional tools" runs only the Excel steps of `tools/gate.sh` (from `JS_TOOLS=` up to `XLL_CC=`, and the test fails when either mark is missing), so a later language step no longer makes it pass the 10 second limit. `GATE GREEN` is checked on the gate text: printed once, after the last step.

- SIMD: the AVX2 kernels that were not faster than the scalar kernel at 1000 lanes (`nominal_and_factors`, and the f64 `combine` and `covariance_step`) are no longer used by the batch functions; f32 `combine` and `covariance_step` keep AVX2 (1.3 to 1.8 times faster than the scalar kernel). Results stay bit for bit equal; no public function changes. See `docs/benchmarks.md`.
- Pages: Kotlin, PHP, Swift and Visual Basic have a page "in preparation" with a link in the Languages line; the gate has a step for each, run when its `gate.sh` exists.
- C library: the shared library names itself (SONAME `libricemath_uncertain_capi.so` on Linux, install name `@rpath/libricemath_uncertain_capi.dylib` on macOS), so a program that links with it starts on another machine; the release workflow checks the name and runs the library from a folder without the build folder.
- README: the Rust examples no longer show the lines that hid the `alloc` feature switch (`# #[cfg(feature = "alloc")]`, `# fn main() {}`). Copy an example into your own project and it compiles with the default features; the README is the crate page only when `alloc` is on. `tests/readme_copy.rs` stops the gate when a Rust example shows a hidden line.
- Release wheels: each wheel job of `wheels.yml` copies `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` into `python/` (`tools/python/stage_licences.sh`) before `maturin build`, and checks each built wheel holds the three files equal to the root copies (`tools/python/check_wheel_licences.py`) before the upload; the gate does both too. `tests/wheel_licences_repo.rs` refuses a workflow that drops either call. The source package job does not stage.
- Package: the gate and `release-ci.yml` test the unpacked crate package (no python3, node or git); `Cargo.toml` `include` leaves out the repository tests `cobol_coverage`, `xll_coverage`, `fn_docs_lint`, `sverif_repo` and `propagate_repo` (the last two are split from `sverif` and `propagate`; no test is lost).
- Fortran, MATLAB, COBOL and Excel XLL: the ratio interval over the C library (Fortran `rm_uncertain_ratio_interval` and `_of` with `rm_ratio_result`; MATLAB `ratio_interval` and `ratio_interval_of`, a struct with a kind text and two limits; COBOL copybook `RMRATIO` with a presence flag for each limit and the statuses 28 to 32 in `RMSTATUS`; Excel XLL `UNCERTAIN.RATIO_INTERVAL`, a row of kind, low and high with #N/A for a limit that does not exist). Each replays `tests/fixtures/ratio.json` with the tolerance of its header. The Excel XLL has no `ratio_interval_of`. These languages have no fraction type: a fraction is two exact numbers divided. The MATLAB wrapper now maps the statuses 28 to 32 by name.
- C library and Python: `rm_uncertain_ratio_interval` and `rm_uncertain_ratio_interval_of` (the ratio interval of the Rust module `ratio`; a kind and two limits, NaN for a limit that does not exist; status codes 28 to 32), and `ratio_interval` and `ratio_interval_of` in both Python forms (the compiled module and ctypes; `None` for a limit that does not exist). Python takes `fractions.Fraction` as an exact number; the C page says that C divides two exact numbers. The other languages build on the C call.
- Gate: the Ada coding rules check (gnatcheck) now runs where the tool is installed: `tools/gate.sh` puts `$HOME/.local/opt/gnatcheck/gate-bin` first on PATH, reads the rule file by absolute path, and is red (with the findings of `gnatcheck.out`) for each exit code other than 0; without the tool the step still prints `SKIPPED: gnatcheck`. A missing AUnit is an error when gprbuild is found. `Check`, `Fit_Line_Bces`, `Fit_Line_Scatter_Ml` and `Fit_Line_Bayes` in `ada/src` are divided into private helpers (cyclomatic complexity 20 or less) with no change of result;
- JavaScript (wasm) and Excel: the ratio interval (`ratioInterval`, `ratioIntervalOf`, `RatioError`, `RATIO_KIND` in `wasm/js/uncertain.js`; Office.js functions `RATIO_INTERVAL` and `RATIO_INTERVAL_OF`), with the export `rm_wasm_ratio_interval`; a limit that does not exist is `null` in JavaScript and empty text in Excel; replayed against `tests/fixtures/ratio.json`; the user pages, `docs/pages/functions.md` and the guide show the calls for Go, Ada, JavaScript and Excel;
- R, Java, C# and Perl: the ratio interval (`ratio_interval` and `ratio_interval_of` in R and Perl, `Uncertain.ratioInterval` and `ratioIntervalOf` with `RatioInterval` and `RatioKind` in Java, `Uncertain.RatioInterval` and `RatioIntervalOf` with `RatioResult` and `RatioKind` in C#); R, Java and C# call the C library, Perl is a pure Perl port; a limit that does not exist is `NA`, an empty `OptionalDouble`, `null` and `undef`; every row of `tests/fixtures/ratio.json` is replayed in each language; fractions are two exact numbers divided.
- Ada: generic child package `Numbers.Ratio` with `Ratio_Interval_Call` and `Ratio_Interval_Of` (the interval of Fieller; the kind is a discriminant and a limit that does not exist has no component), replayed against `tests/fixtures/ratio.json`; fractions are two exact numbers divided.
- Rust: `Uncertain::from_fraction` and `UncertainN::from_fraction` make a value with no uncertain input from an exact `Fraction` (rounded one time; `None` when `Fraction::to_float` gives `None`), and the crate exports `Fraction`. Example: a measured length times 1/3. Dependency: `ricemath-core` is now 0.1.3 (the checked copy is `vendor/generated/ricemath-core`; the old copy folder is deleted).
- CI: the `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests, not on every task branch push; a newer push cancels the older run of the same ref, except for tags and release branches.
- Python: `notebooks/first_steps.ipynb`, a first-steps notebook made by `tools/gen_notebook.py` from `notebooks/first_steps.md`; `tools/check_notebook.py` runs it against the gate's package in the gate (`--check` and the numbers of the outputs).
- COBOL: the weighted mean, `agrees_within`, the fit functions and the line fits with scatter of the C library (18 functions and 6 helper calls), the copybook `RMFITS`, the test program `cobol/tests/fits.cob`, and a coverage test (`tests/cobol_coverage.rs`) that reads the C header; `format`, `format_f32` and `parse` are named on the page as not offered, with the reason.
- Rust: module `ratio` with `ratio_interval`, `ratio_interval_of`, `ratio_interval_of_n` and `RatioInterval`: honest limits (the interval of Fieller) for a ratio of two measured numbers, with an oracle generator `tools/oracle/gen_ratio.py`, a note `docs/expansion/ratio-interval-rs.md` and the guide page `docs/guide/ratio-of-two-measured-numbers.md`.
- Excel XLL: 36 more functions (`ABS`, `ADD`, `ATAN2`, `DIV`, `HYPOT`, `LOG`, `POWI`, `STD_DEV`, `WEIGHTED_MEAN`, `AGREES_WITHIN` and more); the fit and line functions are named on the page as not offered, with the reason; a coverage test reads the C header.
- Ada tests: the AUnit dependency is pinned to `^26.0.0`, because AUnit 27.0.0 crashes in its text reporter after the tests pass (`ada/tests/alire.toml`; only the test manifest needs AUnit, the library manifest is unchanged).
- MATLAB and Fortran: the fit, line fit and weighted mean functions of the C library. MATLAB has 17 new functions (`fit_line_weighted`, `fit_line_york`, `fit_polynomial`, `fit_linear_model`, `fit_gls`, `line_predict`, the line fits with scatter, `weighted_mean` and the related functions) with page sections and replay tests; `fit_parameters` is `correlated_values` applied to a fit result. Fortran binds all 78 C functions under their C names, and both languages have a test that reads the C header and names each function that is missing.
- Perl: the fit functions (`fit_line_weighted`, `fit_line_york`, `fit_polynomial`, `fit_linear_model`, `fit_gls`, `line_predict`, `fit_parameters`) and the weighted mean functions (`weighted_mean`, `weighted_mean_scaled`, `weighted_mean_correlated`, `weights_of_mean`, `agrees_within`, `weighted_mean_of`) as pure Perl, with replay tests and a test that reads the C header. The line fits with scatter (`fit_line_bces`, `line_chi2`, `line_ln_likelihood`, `fit_line_scatter`, `line_scatter_at_chi2`, `fit_line_scatter_ml`, `fit_line_bayes`) are in Perl too, with replay tests of the Rust fixtures.
- R: the fit functions, the line fits with scatter and the weighted mean functions of the C library (20 functions: `fit_line_weighted`, `fit_line_york`, `fit_polynomial`, `fit_linear_model`, `fit_gls`, `line_predict`, `fit_parameters`, `fit_line_bces`, `line_chi2`, `line_ln_likelihood`, `fit_line_scatter`, `line_scatter_at_chi2`, `fit_line_scatter_ml`, `fit_line_bayes`, `weighted_mean`, `weighted_mean_scaled`, `weighted_mean_correlated`, `weights_of_mean`, `agrees_within`, `weighted_mean_of`), with replay tests and a test that reads the C header.
- JavaScript and TypeScript (wasm): `derivative`, `weightedMean`, `weightedMeanScaled`, `weightedMeanCorrelated`, `weightsOfMean`, `agreesWithin` and `weightedMeanOf`, with a test that reads the C header and names each function that the wrapper lacks.
- Ada: the child package `Numbers.Combine` with `Weighted_Mean`, `Weighted_Mean_Scaled`, `Weighted_Mean_Correlated`, `Weights_Of_Mean`, `Agrees_Within` and `Weighted_Mean_Of`; the C function `div` is the operator `/`.
- Python: module `interop` (values of `uncertainties`, `pint` and NumPy in and out) and notebook display and format letters (`.1u`, `S`, `L`, `P`, `e`) on the ctypes value type; see `docs/pages/python-interop.md`.
- Excel add-in: 38 more custom functions: the arithmetic and math functions of the C library (`ABS`, `SQRT`, `ATAN2`, `POWI` and more), the weighted mean functions (`WEIGHTED_MEAN`, `WEIGHTS_OF_MEAN`, `AGREES_WITHIN` and more), and a coverage test that reads the C header. `line_scatter_at_chi2` is the option `targetChi2` of `FIT_LINE_SCATTER`.
- Go: native ports of the text forms of a value with uncertainty (`FormatUncertain`, `ParseUncertain`) and of the weighted mean functions (`WeightedMean`, `WeightedMeanCorrelated`, `WeightedMeanOf` and more); Ada, WebAssembly/JavaScript and the Excel add-in follow.
- C library, C#, Java and Python (ctypes): text forms of a value with uncertainty (`format`, `parse`) and the weighted mean with its checks; Perl, MATLAB, R, Fortran, COBOL, the XLL and the compiled Python module name them as not yet offered.
- Python: `wheels.yml` builds a source package (no built C library; `tools/python/sdist_install_check.sh` checks it) and free-threaded wheels for Python 3.14t (feature `free-threaded`); both are `extra-` artifacts and are not published.
- C library, C#, Java and Python (ctypes): functions for line fits with intrinsic scatter and with upper limits (BCES, chi squared, likelihood, scatter fits, Bayesian fit). The other languages have no fit functions yet.
- C library: the release has archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 on Linux and Windows (built without fused multiply-add and replayed against the baseline results); the normal archives stay baseline.
- Rust: module `format` with `write_uncertain`, `format_uncertain`, `parse_uncertain` (and `f32` writers), `Display` and `FromStr` for `Uncertain`: a value with its uncertainty as text (`1.234+/-0.056`, `1.234(56)`, LaTeX, percent) and back.
- Rust: module `combine` with `weighted_mean`, `weighted_mean_scaled`, `weighted_mean_correlated`, `weights_of_mean`, `agrees_within` and `weighted_mean_of` (weighted mean with chi squared, Birge ratio and correlated inputs).
- Rust: the gate step `tools/check_exact_numbers.py` stops on a rounded decimal literal in the files of `tools/exact_scope.txt` (`src/line_scatter.rs`, `src/line_bayes.rs`); exact numbers stay fractions.
- Rust: module `line_bayes` with `fit_line_bayes` (Gibbs sampler for a line with errors in x and y, scatter and upper limits in y) and `line_bayes_work_len`.
- R: the gate now builds `r/` and runs its testthat tests; `r/README.md` is the user page; the status name `not an input` is `not_an_input` in R errors.

- Ada: the line fits with intrinsic scatter and the Bayesian line fit with upper limits (`Fit_Line_Scatter`, `Fit_Line_Bces`, `Line_Chi2`, `Line_Ln_Likelihood`, `Line_Scatter_At_Chi2`, `Fit_Line_Scatter_Ml`, `Fit_Line_Bayes` of the package `Line_Scatter`).
- WebAssembly (JavaScript) and the Excel add-in: the line fits with intrinsic scatter and the Bayesian line fit with upper limits (`fitLineScatter`, `fitLineBayes` and the others in JavaScript and Excel). Ada follows in a later task.
- Go: the line fits with intrinsic scatter and the Bayesian line fit with upper limits (`FitLineBces`, `LineChi2`, `LineLnLikelihood`, `LineScatterAtChi2`, `FitLineScatter`, `FitLineScatterMl`, `FitLineBayes`, `LineBayesWorkLen`).
- Go, Ada, WebAssembly (JavaScript) and the Excel add-in: the fit functions (weighted line, York line, polynomial, linear model, generalised least squares, line prediction and fit parameters).

- C library, Java and C#: functions for the fits of data with uncertainties (weighted line, York line, polynomial, linear model, generalised least squares, line prediction, fit parameters) and eight new status codes (11 to 18).
- Rust: module `line_scatter` with BCES line fits, `line_chi2`, `line_ln_likelihood`, `line_scatter_at_chi2`, `fit_line_scatter` and `fit_line_scatter_ml` (line fits with errors in both variables and intrinsic scatter in y).
- Rust: module `fit` with weighted line, York line (uncertainty in x and y), polynomial, general linear model and generalised least squares fits; results include the covariance matrix and turn into correlated `Uncertain` values.

- C# and .NET: the assembly `RiceMath.Uncertain` in `csharp/` calls the C library, with tests and a user page.

- C# and .NET: the NuGet package `RiceMath.Uncertain` holds the C library for five platforms; `.github/workflows/nuget.yml` builds and tests it and keeps the file as an artifact; it publishes nothing (the owner's publish repository uploads it).

- `agrees_with` of the Monte Carlo result now also compares the means in Python, Go and Perl, as the Rust and Ada functions do.

- SIMD kernels now need the opt-in `simd` feature. The default scalar build forbids unsafe code.
- C library: `rm_uncertain_monte_carlo` runs a Monte Carlo check with a C callback.
- C library: `rm_uncertain_covariance_matrix` gives the covariance matrix of many handles.
- C library in `capi/`: a static and a shared library, with the header `capi/include/ricemath_uncertain.h`.
- WebAssembly module and JavaScript wrapper with TypeScript declarations (`wasm/`, `wasm/js/`).

## 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- `McResult::agrees_with` now also compares the means. The nominal value must be within `rel_tol` times the Monte Carlo standard deviation of the Monte Carlo mean. Before, it compared only the standard deviations.
- `correlation` now gives exactly 1 for two values that depend on the same inputs in the same way, for example a value and itself. Its result is always between -1 and 1.
- Python package `pyrmathuncertain` 0.1.2: the same changes.

## 0.1.1 (2026-12-08)

- Rust crate `ricemath-uncertain` on crates.io. Python package `pyrmathuncertain` and npm package `@ricemath/uncertain` follow in version 0.1.1 on 2026-12-11.

## 0.1.0 (2026-12-08)

- First release of the Rust crate `ricemath-uncertain` on crates.io.
- `Uncertain` values with first-order propagation and full correlation tracking, and the math functions of one and two values.
- Feature `mc`: Monte Carlo check (`monte_carlo`, `McResult`) with a built-in generator that gives the same result for the same seed.
- `UncertainN<T, N>` for `f32` and `f64`: fixed size, `no_std` without `alloc`.
- Batch functions for slices, covariance, correlated inputs and a validation report in `docs/validation-report.json`.
