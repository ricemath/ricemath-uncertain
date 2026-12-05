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

TABLE_HERE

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
EXAMPLE_SCRIPT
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
