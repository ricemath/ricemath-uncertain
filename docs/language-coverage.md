# Language Function Coverage

Every language package of `ricemath-uncertain` follows the public C header `capi/include/ricemath_uncertain.h`. When a function of the C header has another name or operator in a language, or cannot exist in that language because of how the language manages memory, types, or worksheet cells, the table below gives the reason. Functions that are not yet implemented in a language are tracked in `tools/language_gaps/LANGUAGE.txt` and checked in the gate by `tools/check_language_functions.py`.

| language | function | reason |
| --- | --- | --- |
| ada | `clone` | `Uncertain` is a value record in Ada; assignment copies it without a handle |
| ada | `div` | the name is operator `/` |
| ada | `mul` | the name is operator `*` |
| ada | `neg` | the name is unary operator `-` |
| ada | `sub` | the name is operator `-` |
| ada | `*_work_len*` | Ada functions allocate their own work memory; callers pass no C work buffer |
| excel | `clone` | worksheet cells pass immutable value references without handle ownership |
| excel | `format` | the JavaScript package has no text output; Excel formats numbers itself |
| excel | `format_f32` | Excel cell numbers are 64-bit IEEE 754 doubles only, with no 32-bit float type |
| excel | `free` | the add-in owns value memory; worksheet formulas cannot free handles |
| excel | `line_scatter_at_chi2` | the name is `UNCERTAIN.FIT_LINE_SCATTER` (`targetChi2` argument) |
| excel | `monte_carlo` | takes a callback function, which an Excel worksheet formula cannot pass |
| excel | `*_work_len*` | the add-in allocates its own work memory; worksheet cells pass no C work buffer |
| excel-xll | `*_work_len*` | the XLL manages its own work memory; worksheet cells pass no C work buffer |
| excel-xll | `clone` | values are numeric worksheet cell ranges, not opaque C handles |
| excel-xll | `fit_gls` | the XLL UDF contract accepts two ranges; this C fit needs additional matrix, model and work-buffer arguments |
| excel-xll | `fit_line_bayes` | the XLL UDF contract accepts two ranges; this C fit also needs an options struct and work buffers |
| excel-xll | `fit_line_bces` | the XLL UDF contract accepts two ranges; this C fit needs additional measurement and covariance arrays |
| excel-xll | `fit_line_scatter` | the XLL UDF contract accepts two ranges; this C fit needs additional measurement arrays and fit settings |
| excel-xll | `fit_line_scatter_ml` | the XLL UDF contract accepts two ranges; this C fit needs additional measurement arrays and fit settings |
| excel-xll | `fit_line_weighted` | the XLL UDF contract accepts two ranges; this C fit needs x, y and standard-deviation arrays |
| excel-xll | `fit_line_york` | the XLL UDF contract accepts two ranges; this C fit needs x, y, both standard-deviation arrays and correlations |
| excel-xll | `fit_linear_model` | the XLL UDF contract accepts two ranges; this C fit needs additional model, response and weight arguments |
| excel-xll | `fit_parameters` | the name is `UNCERTAIN.CORRELATED_VALUES` |
| excel-xll | `fit_polynomial` | the XLL UDF contract accepts two ranges; this C fit also needs a polynomial degree and fit settings |
| excel-xll | `format` | the worksheet interface exchanges numeric ranges; this C function writes formatted text into a caller-owned byte buffer |
| excel-xll | `format_f32` | Excel cell numbers are 64-bit IEEE 754 doubles only, with no 32-bit float type |
| excel-xll | `line_chi2` | the XLL UDF contract accepts two ranges; this C tool also needs line parameters and measurement uncertainties |
| excel-xll | `line_ln_likelihood` | the XLL UDF contract accepts two ranges; this C tool also needs line parameters, scatter and measurement uncertainties |
| excel-xll | `line_predict` | the XLL UDF contract accepts two ranges; this C tool needs parameter and covariance arrays plus an x value |
| excel-xll | `line_scatter_at_chi2` | the XLL UDF contract accepts two ranges; this C tool also needs measurement uncertainties and a target chi2 |
| excel-xll | `monte_carlo` | takes a C function pointer callback, which an Excel worksheet formula cannot pass |
| excel-xll | `parse` | the worksheet interface exchanges numeric ranges; this C function consumes a byte string and returns parse diagnostics |
| excel-xll | `ratio_interval_of` | the XLL UDF contract accepts two ranges; this handle-based C function also needs k; use UNCERTAIN.CORRELATION with UNCERTAIN.RATIO_INTERVAL for shared inputs |
| excel-xll | `version` | the computational UDF interface returns numeric ranges; this C function returns a pointer to version text for C callers |
| excel-xll | `weighted_mean_correlated` | the two-range mean interface takes values and standard deviations; this C function needs a covariance matrix and work buffers |
| excel-xll | `weighted_mean_of` | the mean UDF consumes numeric values and standard deviations; this C function consumes an array of opaque uncertain handles and returns a handle plus statistics |
| go | `format_f32` | the name is `FormatUncertainF32` |
| go | `parse` | the name is `ParseUncertain` |
| go | `*_work_len*` | Go functions allocate their own work slices; callers pass no C work buffer |
| matlab | `fit_parameters` | the name is `ricemath.uncertain.correlated_values` |
| matlab | `format_f32` | the MEX binding passes double-precision numbers only, with no single-precision form |
| matlab | `*_work_len*` | the MEX gateway allocates its own work memory; MATLAB callers pass no C work buffer |
| perl | `clone` | `Uncertain` objects are immutable references managed by Perl reference counting |
| perl | `format` | the name is `format_uncertain` |
| perl | `format_f32` | Perl scalars use double-precision floating-point numbers, with no 32-bit float type |
| perl | `parse` | the name is `parse_uncertain` |
| perl | `*_work_len*` | pure Perl allocates its own arrays; callers pass no C work buffer |
| r | `format_f32` | R numeric vectors are 64-bit double precision only, with no 32-bit float type |
| wasm | `*_work_len*` | the JavaScript wrapper allocates work memory inside WebAssembly; callers pass no C work buffer |
| ada | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| fortran | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| matlab | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| perl | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| r | `exact_i64` | R core integers are signed 32-bit and numeric values are binary64; neither can carry 2^53 + 1 to a checked 64-bit constructor |
| excel | `exact_i64` | a worksheet cell is a 64-bit double and cannot hold 2^53 + 1, so no whole number reaches the checked constructor |
| excel-xll | `exact_i64` | a worksheet cell is a 64-bit double and cannot hold 2^53 + 1, so no whole number reaches the checked constructor |
| cobol | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| kotlin | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| php | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| swift | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| vb | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with `python3 -I tools/check_language_functions.py --write`. After a merge conflict in tools/language_gaps.txt or in this folder: take the version of the base (when the base does not have the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of finished functions.
