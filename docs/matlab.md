# MATLAB and Octave

## Status

The functions `ricemath.uncertain.*` call the C library through one MEX gateway. The
package is not published: there is no File Exchange upload and no Octave package index entry.

## Build with Octave

From the repository root, build the C library and the MEX file (these are the commands of
`tools/gate.sh`):

```sh
cargo build --release -p ricemath-uncertain-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_uncertain_mex.mex
```

Then, in Octave:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To install an Octave package instead, run `addpath('matlab/pkg')`, then
`tarball = build_pkg(tempname(), 'target/matlab/ricemath_uncertain_mex.mex')` and
`pkg install -local <tarball>` followed by `pkg load ricemath-uncertain`. `build_pkg` writes
the staging folder and the file `ricemath-uncertain-<version>.tar.gz` under its first
argument and never writes into the repository.

## Build with MATLAB

Build the C library as above, then run in MATLAB:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
    target/release/libricemath_uncertain_capi.a -output ricemath_uncertain_mex
```

The gate does not run this step: it has no MATLAB licence. Running `checkcode` is a step
for the owner (decision D54).

## API

Every function is called as `ricemath.uncertain.<name>`. Numbers and handles are real `double`
arrays. A value is an opaque handle ID; free it with `ricemath.uncertain.free`. Operations
broadcast their array arguments. Functions of a handle that return numbers (`nominal`,
`std_dev`, `variance`, `derivative`, `covariance`, `correlation`) return `double` arrays.

Each function has two output forms. With one output, a C status throws an error with the
identifier `ricemath:uncertain:<status name>`, with spaces in the name written as `_`, for
example `ricemath:uncertain:invalid_std_dev`. With two outputs, `[result, err] = ...` returns
`result = []` and a struct `err` with the fields `status`, `kind_name` and `message`; `err`
is `[]` on success. A wrong argument count or type always throws
`ricemath:uncertain:invalid_argument`.

| C export | MATLAB call (arguments) | Result |
|---|---|---|
| `rm_uncertain_status_name` | `ricemath.uncertain.status_name(status)` | Character vector |
| `rm_uncertain_new` | `ricemath.uncertain.new(nominal, std_dev)` | New owned handle array |
| `rm_uncertain_exact` | `ricemath.uncertain.exact(value)` | New owned handle array |
| `rm_uncertain_free` | `ricemath.uncertain.free(x)` | Empty array; releases handles |
| `rm_uncertain_clone` | `ricemath.uncertain.clone(x)` | New owned handle array |
| `rm_uncertain_neg` | `ricemath.uncertain.neg(x)` | New owned handle array |
| `rm_uncertain_add` | `ricemath.uncertain.add(a, b)` | New owned handle array |
| `rm_uncertain_sub` | `ricemath.uncertain.sub(a, b)` | New owned handle array |
| `rm_uncertain_mul` | `ricemath.uncertain.mul(a, b)` | New owned handle array |
| `rm_uncertain_div` | `ricemath.uncertain.div(a, b)` | New owned handle array |
| `rm_uncertain_nominal` | `ricemath.uncertain.nominal(x)` | Double array |
| `rm_uncertain_std_dev` | `ricemath.uncertain.std_dev(x)` | Double array |
| `rm_uncertain_variance` | `ricemath.uncertain.variance(x)` | Double array |
| `rm_uncertain_derivative` | `ricemath.uncertain.derivative(value, input)` | Double array |
| `rm_uncertain_covariance` | `ricemath.uncertain.covariance(a, b)` | Double array |
| `rm_uncertain_correlation` | `ricemath.uncertain.correlation(a, b)` | Double array |
| `rm_uncertain_exp` | `ricemath.uncertain.exp(x)` | New owned handle array |
| `rm_uncertain_exp2` | `ricemath.uncertain.exp2(x)` | New owned handle array |
| `rm_uncertain_exp_m1` | `ricemath.uncertain.exp_m1(x)` | New owned handle array |
| `rm_uncertain_ln` | `ricemath.uncertain.ln(x)` | New owned handle array |
| `rm_uncertain_ln_1p` | `ricemath.uncertain.ln_1p(x)` | New owned handle array |
| `rm_uncertain_log10` | `ricemath.uncertain.log10(x)` | New owned handle array |
| `rm_uncertain_log2` | `ricemath.uncertain.log2(x)` | New owned handle array |
| `rm_uncertain_sqrt` | `ricemath.uncertain.sqrt(x)` | New owned handle array |
| `rm_uncertain_cbrt` | `ricemath.uncertain.cbrt(x)` | New owned handle array |
| `rm_uncertain_sin` | `ricemath.uncertain.sin(x)` | New owned handle array |
| `rm_uncertain_cos` | `ricemath.uncertain.cos(x)` | New owned handle array |
| `rm_uncertain_tan` | `ricemath.uncertain.tan(x)` | New owned handle array |
| `rm_uncertain_asin` | `ricemath.uncertain.asin(x)` | New owned handle array |
| `rm_uncertain_acos` | `ricemath.uncertain.acos(x)` | New owned handle array |
| `rm_uncertain_atan` | `ricemath.uncertain.atan(x)` | New owned handle array |
| `rm_uncertain_sinh` | `ricemath.uncertain.sinh(x)` | New owned handle array |
| `rm_uncertain_cosh` | `ricemath.uncertain.cosh(x)` | New owned handle array |
| `rm_uncertain_tanh` | `ricemath.uncertain.tanh(x)` | New owned handle array |
| `rm_uncertain_asinh` | `ricemath.uncertain.asinh(x)` | New owned handle array |
| `rm_uncertain_acosh` | `ricemath.uncertain.acosh(x)` | New owned handle array |
| `rm_uncertain_atanh` | `ricemath.uncertain.atanh(x)` | New owned handle array |
| `rm_uncertain_abs` | `ricemath.uncertain.abs(x)` | New owned handle array |
| `rm_uncertain_erf` | `ricemath.uncertain.erf(x)` | New owned handle array |
| `rm_uncertain_erfc` | `ricemath.uncertain.erfc(x)` | New owned handle array |
| `rm_uncertain_gamma` | `ricemath.uncertain.gamma(x)` | New owned handle array |
| `rm_uncertain_log` | `ricemath.uncertain.log(x, base)` | New owned handle array |
| `rm_uncertain_powf` | `ricemath.uncertain.powf(x, exponent)` | New owned handle array |
| `rm_uncertain_powi` | `ricemath.uncertain.powi(x, exponent)` | New owned handle array |
| `rm_uncertain_pow` | `ricemath.uncertain.pow(a, b)` | New owned handle array |
| `rm_uncertain_atan2` | `ricemath.uncertain.atan2(a, b)` | New owned handle array |
| `rm_uncertain_hypot` | `ricemath.uncertain.hypot(a, b)` | New owned handle array |
| `rm_uncertain_correlated_values` | `ricemath.uncertain.correlated_values(nominals, cov)` | Column of n new owned handles |
| `rm_uncertain_covariance_matrix` | `ricemath.uncertain.covariance_matrix(values)` | Column of n*n covariance entries in row-major order |
| `rm_uncertain_monte_carlo` | `ricemath.uncertain.monte_carlo(inputs, f, samples, seed)` | Column [mean; std_dev; low; high; samples] |
| `rm_uncertain_version` | `ricemath.uncertain.version()` | Character vector |

Here `input`, `a`, `b` and `x` denote handle arrays. `value` is a numeric
argument of `exact` and a handle argument of `derivative`; `nominal`, `std_dev`,
`base`, `exponent` and `status` are numeric arguments. `powi` requires
an int32-range integral exponent. Handle results have the broadcast argument shape;
`clone` preserves input identities. `free` returns an empty array.
`correlated_values(nominals, cov)` takes vectors: n nominals and n*n row-major
covariance entries. `covariance_matrix(values)` takes a handle vector and returns
its covariance entries as a column, rather than a square MATLAB matrix.
`monte_carlo(inputs, f, samples, seed)` takes a handle vector and a function handle
`f` accepting a column of sampled values and returning one real scalar. Samples
is a nonnegative exactly represented integer; seed may also be a scalar `uint64`.
Its five result entries correspond to the C result fields `mean`, `std_dev`,
`low`, `high`, `samples`; low/high are the 2.5%/97.5% quantiles. Callback errors
retain their original identifier. See [C API status codes](c-api.md#status-codes)
for every C error; invalid handle IDs throw `ricemath:uncertain:invalid_argument`.

## Bits

Results are the binary64 values that the C library returns; the gateway adds no rounding.
`matlab/tests/test_replay.m` replays every fixture row of the Rust core through the gateway
and compares the bits, the status codes and the detail fields of each result.

## Lint and tests

The gate runs these MATLAB steps: `python3 tools/matlab/gen_mex.py --check` (the files in
`matlab/generated/` match the C header), `mh_style`, `mh_lint` and `mh_metric` of miss_hit
on `matlab/`, the C lint of `matlab/src/mex_core.c`, and the Octave tests
`matlab/tests/test_*.m` with the MEX build and the replay. A lint exception is written only
as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`, always with a reason.

## Example

The script `matlab/examples/example.m`:

```matlab
% EXAMPLE Typical calls of ricemath.uncertain and one error in the two-output form.
% Copyright (c) 2026 Kevin J. Rice
a = ricemath.uncertain.new(10, 0.3);
b = ricemath.uncertain.new(4, 0.4);
total = ricemath.uncertain.add(a, b);
product = ricemath.uncertain.mul(a, b);
root = ricemath.uncertain.sqrt(a);
handles = [total, product, root];
labels = {'add', 'mul', 'sqrt'};
for k = 1:numel(handles)
    nominal = ricemath.uncertain.nominal(handles(k));
    spread = ricemath.uncertain.std_dev(handles(k));
    fprintf('%s: %.12g +- %.12g\n', labels{k}, nominal, spread);
end
slope = ricemath.uncertain.derivative(product, a);
fprintf('derivative of mul by a: %.12g\n', slope);
[~, err] = ricemath.uncertain.new(1, -1);
fprintf('error: %d %s\n', err.status, err.kind_name);
fprintf('message: %s\n', err.message);
ricemath.uncertain.free([a, b, total, product, root]);
```

Its output:

<!-- expected output of matlab/examples/example.m -->

```text
add: 14 +- 0.5
mul: 40 +- 4.17612260356
sqrt: 3.16227766017 +- 0.0474341649025
derivative of mul by a: 4
error: 1 invalid_std_dev
message: standard deviation must be nonnegative and not NaN (invalid_std_dev)
```

`matlab/tests/test_docs.m` runs the script and keeps this output equal to the document.
