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
| excel | `format_f32` | Excel cell numbers are 64-bit IEEE 754 doubles only, with no 32-bit float type |
| excel | `free` | the add-in owns value memory; worksheet formulas cannot free handles |
| excel | `line_scatter_at_chi2` | the name is `UNCERTAIN.FIT_LINE_SCATTER` (`targetChi2` argument) |
| excel | `monte_carlo` | takes a callback function, which an Excel worksheet formula cannot pass |
| excel | `*_work_len*` | the add-in allocates its own work memory; worksheet cells pass no C work buffer |
| excel-xll | `clone` | values are numeric worksheet cell ranges, not opaque C handles |
| excel-xll | `fit_parameters` | the name is `UNCERTAIN.CORRELATED_VALUES` |
| excel-xll | `format_f32` | Excel cell numbers are 64-bit IEEE 754 doubles only, with no 32-bit float type |
| excel-xll | `monte_carlo` | takes a C function pointer callback, which an Excel worksheet formula cannot pass |
| excel-xll | `*_work_len*` | the XLL manages its own work memory; worksheet cells pass no C work buffer |
| go | `format_f32` | the name is `FormatUncertainF32` |
| go | `parse` | the name is `ParseUncertain` |
| go | `*_work_len*` | Go functions allocate their own work slices; callers pass no C work buffer |
| matlab | `fit_parameters` | the name is `ricemath.uncertain.correlated_values` |
| matlab | `format_f32` | the MEX binding passes double-precision numbers only, with no single-precision form |
| matlab | `*_work_len*` | the MEX gateway allocates its own work memory; MATLAB callers pass no C work buffer |
| perl | `clone` | `Uncertain` objects are immutable references managed by Perl reference counting |
| perl | `format_f32` | Perl scalars use double-precision floating-point numbers, with no 32-bit float type |
| perl | `*_work_len*` | pure Perl allocates its own arrays; callers pass no C work buffer |
| r | `format_f32` | R numeric vectors are 64-bit double precision only, with no 32-bit float type |
| wasm | `*_work_len*` | the JavaScript wrapper allocates work memory inside WebAssembly; callers pass no C work buffer |
| ada | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| cobol | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| csharp | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| fortran | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| go | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| java | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| matlab | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| perl | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| r | `exact_i64` | the caller has the plain constructor; this language gets the checked one with its next change of the C interface |
| excel | `exact_i64` | a worksheet cell is a 64-bit double and cannot hold 2^53 + 1, so no whole number reaches the checked constructor |
| excel-xll | `exact_i64` | a worksheet cell is a 64-bit double and cannot hold 2^53 + 1, so no whole number reaches the checked constructor |

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with `python3 -I tools/check_language_functions.py --write`. After a merge conflict in tools/language_gaps.txt or in this folder: take the version of the base (when the base does not have the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of finished functions.
