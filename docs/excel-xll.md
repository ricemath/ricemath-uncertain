# Excel XLL

## Install

The native add-in supports **64-bit Excel for Windows desktop only**. It is
not published. The XLL is never code-signed. The Wine harness tests the C API
boundary without launching Excel. You must install the add-in and check a real
Excel workbook by hand.

To build the XLL, you need mingw-w64 (`x86_64-w64-mingw32-gcc`) and the
`x86_64-pc-windows-gnu` Rust target. From the repository root, build the C
static library with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-uncertain-capi
```

Link that library into `target/xll/ricemath_uncertain.xll`. Use the
Rust-reported native static libraries and `-static-libgcc` for the XLL. There
is no signing step or certificate placeholder.

## Which route

Use the [Office.js add-in](excel.md) where its custom-function runtime is
available: Excel on the web, Mac and Windows. It needs an HTTPS server and the
Office.js runtime. The XLL runs inside Windows desktop Excel without a web
server and is the faster route for large sheets; no comparative benchmark is
claimed here. Both use the same `UNCERTAIN.<ID>` names: load only one route.
Their argument representations differ: Office.js uses wrapper-owned objects;
the XLL uses numeric worksheet ranges.

## Functions

All numbers are double precision. An affine value is a two-column range with
first row `[nominal, 0]`, then `[identity, coefficient]` rows. An identity is an
integer from 1 through 2^53 - 1; identities must increase strictly. Each
coefficient multiplies an independent unit-variance input and has the value's
unit. Equal identities share the same input across ranges, preserving
correlation. A one-row `[nominal, 0]` range is exact. The same cells may be
flattened into one even-width row `[nominal, 0, identity, coefficient, ...]`.

Matrix inputs contain one flattened affine value per row, with a common width;
use zero coefficients to pad absent terms while preserving valid identities.
`CORRELATED_VALUES` returns this format, with fresh identities from the reserved
upper half (starting at 2^52); do not reuse those identities for manual inputs.
Keep all returned columns when passing a result to another function. Unary
results are one flattened row. Spill results must be copied before another
call on the same thread; the native return storage lasts until that next call.

| Excel name | Arguments, units and result | C function |
|---|---|---|
| `UNCERTAIN.COVARIANCE` | `a, b`: affine ranges, each in its own unit. Returns covariance in units of a times b. | `rm_uncertain_covariance` |
| `UNCERTAIN.CORRELATION` | `a, b`: affine ranges. Returns a dimensionless coefficient; either zero deviation gives `#NUM!`. | `rm_uncertain_correlation` |
| `UNCERTAIN.COVARIANCE_MATRIX` | `a`: n rows of flattened affine values, 1 <= n <= 4096. Returns an n-by-n matrix; entry (i,j) has units of input i times input j. | `rm_uncertain_covariance_matrix` |
| `UNCERTAIN.CORRELATED_VALUES` | `a`: n numeric nominals, flattened in row order; `b`: finite, symmetric, positive-semidefinite n-by-n covariance matrix, 1 <= n <= 4096. Nominals have each input's unit; covariances have product units. Returns n flattened affine rows. | `rm_uncertain_correlated_values` |
| `UNCERTAIN.ERF` | `a`: dimensionless affine range. Returns a dimensionless affine row. | `rm_uncertain_erf` |
| `UNCERTAIN.ERFC` | `a`: dimensionless affine range. Returns a dimensionless affine row. | `rm_uncertain_erfc` |
| `UNCERTAIN.GAMMA` | `a`: dimensionless affine range. Nonpositive integers are poles; large arguments can overflow. Returns a dimensionless affine row. | `rm_uncertain_gamma` |
| `UNCERTAIN.ABS` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_abs` |
| `UNCERTAIN.ACOS` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_acos` |
| `UNCERTAIN.ACOSH` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_acosh` |
| `UNCERTAIN.ASINH` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_asinh` |
| `UNCERTAIN.ATAN` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_atan` |
| `UNCERTAIN.ATANH` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_atanh` |
| `UNCERTAIN.CBRT` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_cbrt` |
| `UNCERTAIN.COS` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_cos` |
| `UNCERTAIN.COSH` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_cosh` |
| `UNCERTAIN.EXP2` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_exp2` |
| `UNCERTAIN.EXP_M1` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_exp_m1` |
| `UNCERTAIN.LN_1P` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_ln_1p` |
| `UNCERTAIN.LOG10` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_log10` |
| `UNCERTAIN.LOG2` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_log2` |
| `UNCERTAIN.NEG` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_neg` |
| `UNCERTAIN.SINH` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_sinh` |
| `UNCERTAIN.TAN` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_tan` |
| `UNCERTAIN.TANH` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_tanh` |
| `UNCERTAIN.ATAN2` | `a, b`: affine ranges. Shared identities keep their correlation. Returns an affine row. | `rm_uncertain_atan2` |
| `UNCERTAIN.DIV` | `a, b`: affine ranges. Shared identities keep their correlation. Returns an affine row. | `rm_uncertain_div` |
| `UNCERTAIN.HYPOT` | `a, b`: affine ranges. Shared identities keep their correlation. Returns an affine row. | `rm_uncertain_hypot` |
| `UNCERTAIN.POW` | `a, b`: affine ranges. Shared identities keep their correlation. Returns an affine row. | `rm_uncertain_pow` |
| `UNCERTAIN.SUB` | `a, b`: affine ranges. Shared identities keep their correlation. Returns an affine row. | `rm_uncertain_sub` |
| `UNCERTAIN.LOG` | `a`: affine range; `b`: a number (real value, no uncertainty). Returns an affine row. | `rm_uncertain_log` |
| `UNCERTAIN.POWF` | `a`: affine range; `b`: a number (real value, no uncertainty). Returns an affine row. | `rm_uncertain_powf` |
| `UNCERTAIN.POWI` | `a`: affine range; `b`: a whole number that fits a 32-bit integer. Returns an affine row. | `rm_uncertain_powi` |
| `UNCERTAIN.STD_DEV` | `a`: affine range. Returns the standard deviation as one number, in the unit of the value. | `rm_uncertain_std_dev` |
| `UNCERTAIN.WEIGHTED_MEAN` | `a`: range of values; `b`: range of standard deviations with the same count. Returns one row of six numbers: mean, internal deviation, chi2, degrees of freedom, Birge ratio, external deviation. | `rm_uncertain_weighted_mean` |
| `UNCERTAIN.AGREES_WITHIN` | `a`: range of four numbers `a, u_a, b, u_b`; `b`: range of two numbers `correlation, k`. Returns 1 when the values agree within k sigma, else 0. | `rm_uncertain_agrees_within` |
| `UNCERTAIN.RATIO_INTERVAL` | `a`: range of four numbers `a, u_a, b, u_b`; `b`: range of two numbers `correlation, k`. Returns one row of three cells: the kind (0 Bounded, 1 Outside, 2 AtMost, 3 AtLeast, 4 Unlimited), the low limit and the high limit. A limit that does not exist is the error value #N/A, not a number. | `rm_uncertain_ratio_interval` |
| `UNCERTAIN.ASIN` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_asin` |
| `UNCERTAIN.EXP` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_exp` |
| `UNCERTAIN.LN` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_ln` |
| `UNCERTAIN.SIN` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_sin` |
| `UNCERTAIN.SQRT` | `a`: dimensionless affine range. Returns an affine row (nominal, 0, then identity and coefficient pairs). | `rm_uncertain_sqrt` |
| `UNCERTAIN.ADD` | `a, b`: affine ranges. Shared identities keep their correlation. Returns an affine row. | `rm_uncertain_add` |
| `UNCERTAIN.MUL` | `a, b`: affine ranges. Shared identities keep their correlation. Returns an affine row. | `rm_uncertain_mul` |
| `UNCERTAIN.WEIGHTED_MEAN_SCALED` | `a`: values; `b`: standard deviations. Returns the six WEIGHTED_MEAN statistics with external deviation scaled by at least one. | `rm_uncertain_weighted_mean_scaled` |
| `UNCERTAIN.WEIGHTS_OF_MEAN` | `a`: positive standard deviations. Returns one row of normalized weights, up to 16384 columns. | `rm_uncertain_weights_of_mean` |

The two-argument functions register as `QQQ$`; the one-argument functions as
`QQ$`. The C exports are `xll_<lowercase ID>`; their second pointer is unused
for a one-argument function. All computation goes through the C library and
Rust core, with transcendental math through `libm`.

## Not offered

These functions of the C library are not in the XLL. Each has a reason.

- The line and model fits (`fit_line_weighted`, `fit_line_york`, `fit_line_bces`, `fit_line_scatter`, `fit_line_scatter_ml`, `fit_line_bayes`, `fit_polynomial`, `fit_linear_model`, `fit_gls`, `line_scatter_at_chi2`) and the line tools (`line_chi2`, `line_ln_likelihood`, `line_predict`): each takes four to fourteen arguments (arrays, options and work memory). Every UDF of this add-in has two range arguments, and the cell layout for the fit results is not decided.
- `ratio_interval_of`: it takes two handles and `k`, and a UDF has two range arguments. For two values that share an input, read their correlation with `UNCERTAIN.CORRELATION` and give it to `UNCERTAIN.RATIO_INTERVAL`. There is no fraction type: to get an exact fraction, divide two exact numbers.
- `weighted_mean_correlated` needs a covariance matrix and work buffers. `weighted_mean_of` consumes opaque handles and returns a handle plus statistics. The mean UDF instead consumes numeric values and standard deviations and returns six statistics.
- `format`, `format_f32` and `parse`: they work with text in a caller buffer. Excel formats and reads numbers itself.
- `new`, `exact`, `exact_i64`, `clone`, `free`, `nominal`, `variance`, `derivative`, `fit_parameters`: handles do not exist in a cell, and a worksheet cell is a 64-bit double that cannot hold 2^53 + 1. An affine range holds the value.
- `monte_carlo`: it takes a callback, and a cell function cannot pass one.
- `version`, `status_name`, `combine_work_len`, `fit_work_len_gls`, `fit_work_len_normal`, `line_bayes_work_len`: they manage buffers and text for a C caller.

The uncertain forms with the ending `_U` do not exist in the C header, so the XLL has none.

## Errors

The XLL returns `#NUM!` for C statuses 1–4 and 8, invalid affine shapes or
identities, and any nonfinite numeric output. It returns `#VALUE!` for failed
Excel coercion, allocation failures, null boundary arguments and other C
errors. Correlation with an exact value gives `#NUM!`, since its result is
nonfinite. These are cell errors, not strings or hover messages.

The C status enum numbers are: `OK` = 0, `INVALID_STD_DEV` = 1,
`DIMENSION_MISMATCH` = 2, `NON_FINITE_COVARIANCE` = 3, `NOT_SYMMETRIC` = 4,
`NULL_POINTER` = 5, `PANIC` = 6, `UNKNOWN_ERROR` = 7,
`NOT_POSITIVE_SEMIDEFINITE` = 8, `VAR_ID_EXHAUSTED` = 9, and
`NOT_AN_INPUT` = 10 (each prefixed `RM_UNCERTAIN_` in C).
The Excel error enum numbers are `xlerrNum` = 36 and `xlerrValue` = 15.
See the [C API](c-api.md) for ownership and status details.

## Install and unblock

Do these steps by hand on Windows:

1. Copy `ricemath_uncertain.xll` to a trusted folder that you control.
2. The add-in is never code-signed. For a downloaded file, right-click the
   copied XLL, select **Properties**, tick **Unblock**, then select **Apply**
   and **OK** before adding it to Excel. Unblock appears when Windows has
   marked the file as downloaded; it may be absent for a local build.
3. In 64-bit Excel, use **File > Options > Add-ins**, select **Excel Add-ins**
   in **Manage**, choose **Go > Browse**, select the XLL and enable it.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Follow
   your organisation's policy; do not disable security controls globally.
   A policy that requires signing cannot be satisfied by this unsigned XLL.
5. Load only one of the XLL and Office.js add-in, then check a workbook using
   the affine ranges described above.

## The declarations

`excel-xll/src/xll_abi.h` contains our own declarations written from interface
facts in the public Excel C API reference. No Microsoft SDK file is in the
repository or fetched by the build. These declarations are project code under
the repository's MIT OR Apache-2.0 licence; they are not an SDK redistribution.
The header's source record covers `XLOPER12`, `Excel12v`, `xlfRegister`,
`xlGetName`, `xlFree`, `xlCoerce` and `xlAutoOpen`: source = public Excel C API
reference; locator = missing; read = via task packet. No more precise source
locator is asserted here.

Compile-time size checks pin `sizeof(XLOPER12)` to 32 bytes and the `xltype`
offset to 24 bytes on Win64: a 24-byte union, a four-byte type and eight-byte
alignment. The callback harness checks registration, type strings, coercion,
release calls and lifecycle exports. Those checks do not replace an Excel
installation test.

## Example

The harness constructs dimensionless `x = [1, 0, 1, 0.1]` (nominal 1,
standard deviation 0.1). It calls three different UDFs: covariance, error
function and gamma. For each unary result it prints the nominal and absolute
single-input coefficient as the standard deviation. Its exact value is
`[1, 0]`; correlation of two exact values gives the fourth, `#NUM!`, case.
Numbers use `%.12g` (12 significant digits, without padding zeros).
The block below is generated from those exported UDF calls and checked by
the harness; it is an example transcript, not an oracle fixture.

<!-- expected output of the XLL harness example -->
```text
UNCERTAIN.COVARIANCE(x,x): 0.01
UNCERTAIN.ERF(x): 0.84270079295 +/- 0.0415107497421
UNCERTAIN.GAMMA(x): 1 +/- 0.0577215664902
UNCERTAIN.CORRELATION(exact,exact): #NUM!
```

## Technical notes

For maintainers.

### Build and gate

Install mingw-w64 (`x86_64-w64-mingw32-gcc`), the `x86_64-pc-windows-gnu` Rust
target, Wine and the other gate prerequisites, then run from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The gate links the C static library into `target/xll/ricemath_uncertain.xll` and builds
`target/xll/harness.exe`. The full gate must exit zero with last line `GATE GREEN`;
inspect `SKIPPED` messages because optional XLL tools may be absent.

### Lint and tests

The gate uses mingw-w64 GCC with `-std=c11 -O2`, includes `capi/include` and
`excel-xll/src`, and enables:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

`clang-tidy` uses `excel-xll/.clang-tidy`, the Windows target and mingw headers;
all enabled warnings are errors. `cppcheck` uses `--platform=win64`, C11,
`--enable=warning,style,performance,portability`, `--inline-suppr` and
`--error-exitcode=1`. The only permitted exception spellings are
`// NOLINT(<check>): <reason>` and `// cppcheck-suppress <id> ; <reason>`.

The harness supplies the Excel callback, loads the real XLL exports and
replays generated results from the Rust core, including the oracle fixture
rows. `excel-xll/tests/docs.c` is included in `harness.c`, so the unchanged
GCC compile and analyzer commands check it. Clang sees its external
declaration in the harness; it can also lint `docs.c` as a separate translation
unit without a C-source include warning. It verifies one table row for every
registered Excel id and compares the following example line by line, printing
the first difference with its document line number.

Run the focused replay and document check after the cross build, from the
repository root (the document path is `docs/excel-xll.md` relative to it):

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-uncertain-wasm --example core_results -- --xll-records > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_uncertain.xll target/xll/fixture_results.tsv tests/fixtures
```

The isolated Wine prefix is `target/xll/wine`. The empty DLL overrides disable
`mscoree` and `mshtml`; `WINEDEBUG=-all` suppresses Wine diagnostics. No Excel
installation or web server is needed for this harness.
