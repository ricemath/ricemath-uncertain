# C library

The C library is a thin layer over the Rust crate. It has no formula of its own:
all calculations use the crate's first-order propagation with full correlation
tracking. The C99 header is `capi/include/ricemath_uncertain.h`.

## Build and link on Linux

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-uncertain-capi
```

Compile and link a program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link with the shared library and give the loader its directory at run time:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_uncertain_capi -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Calls and ownership

Names follow `rm_uncertain_<name>`, using the Rust method name for methods.
Arithmetic uses `add`, `sub`, `mul`, `div` and `neg`; the header lists every call.
`new` creates an independent input from a nominal value and standard deviation;
`exact` creates a value with zero uncertainty. `correlated_values` takes `n`
nominals and a row-major `n * n` covariance matrix, then writes `n` handles.
`covariance_matrix` takes `n` handles (`rm_uncertain *const *`) and writes the
row-major `n * n` covariance matrix; null `values`, null `out` or a null element
give status 5.

A handle is an opaque `rm_uncertain *`, owned by the caller. Free every returned
handle exactly once with `rm_uncertain_free`. Do not use a freed handle. A clone
is separately owned and keeps the correlations of the original; constructing a
new independent input does not retain them. Each arithmetic or math result is
also a new owned handle.

Most calls return an `int32_t` status and write their result through the last
argument. Check the status before using the result. Outputs are written only on
success; errors and caught panics leave every output unchanged. Input reads
finish before output writes. An output may replace an input pointer variable,
but retain the original handle so that it can still be freed.

## Status codes

| Constant | Value | `rm_uncertain_status_name` | Meaning |
|---|---:|---|---|
| `RM_UNCERTAIN_OK` | 0 | `ok` | Success |
| `RM_UNCERTAIN_INVALID_STD_DEV` | 1 | `invalid_std_dev` | Negative or NaN standard deviation |
| `RM_UNCERTAIN_DIMENSION_MISMATCH` | 2 | `dimension_mismatch` | Covariance dimensions differ or are too large |
| `RM_UNCERTAIN_NON_FINITE_COVARIANCE` | 3 | `non_finite_covariance` | Nonfinite covariance entry |
| `RM_UNCERTAIN_NOT_SYMMETRIC` | 4 | `not_symmetric` | Asymmetric covariance matrix |
| `RM_UNCERTAIN_NULL_POINTER` | 5 | `null_pointer` | Null input or output pointer |
| `RM_UNCERTAIN_PANIC` | 6 | `panic` | A Rust unwinding panic was caught |
| `RM_UNCERTAIN_UNKNOWN_ERROR` | 7 | `unknown_error` | Unrecognized core error |
| `RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE` | 8 | `not_positive_semidefinite` | Indefinite covariance matrix |
| `RM_UNCERTAIN_VAR_ID_EXHAUSTED` | 9 | `var_id_exhausted` | Independent input identities exhausted |

`rm_uncertain_status_name` returns `unknown` for an unrecognized status code.
That function and `rm_uncertain_version` return immutable, NUL-terminated strings
valid for the library's lifetime. Do not free these strings.

## Pointer, panic and thread rules

Null input or output pointers return `RM_UNCERTAIN_NULL_POINTER`, including for
`correlated_values` with `n == 0`. The exception is `rm_uncertain_free(NULL)`,
which does nothing. A non-null pointer must be valid: input handles must be live,
arrays must be aligned and readable for the stated sizes, and outputs must be
aligned and writable for the result. The library cannot validate arbitrary
non-null pointers.

Core calls catch unwinding Rust panics and return `RM_UNCERTAIN_PANIC` without
writing outputs. `rm_uncertain_free` catches unwinding panics but returns no
status. Failed allocation stops the process; an abort cannot be caught.
Floating-point domain errors can produce NaN or infinity with a success status.
An undefined derivative, such as `sqrt` at zero for an uncertain input, gives a
NaN standard deviation (design point U4 in `PLAN.md`). An exact value has no
input derivatives and therefore zero uncertainty, as described in
`docs/derivatives.md`. Correlation is NaN if either standard deviation is zero.

Calls may run concurrently, including reads of the same handle. The only global
state is the core's atomic input identity counter. Synchronize freeing a handle
with all uses of that handle, and synchronize writes to shared output storage.

## Example

`capi/examples/example.c` constructs correlated inputs, prints the nominal value
and standard deviation of four results, prints the correlation of the product
and ratio, then demonstrates an invalid standard deviation. It checks successful
calls and frees all handles. Compile it with either command above, replacing
`prog.c` with `capi/examples/example.c`. The gate compiles and runs both forms and
compares their output with this block:

<!-- expected output of capi/examples/example.c -->
```text
x * y: 6 1.47309198626562
x / y: 1.5 0.213600093632938
x - x: 0 0
sin(x): 0.141120008059867 0.395996998640178
correlation: -0.13506960331637
status: 1 invalid_std_dev
```

## Not yet exposed

The C library does not yet expose the Monte Carlo mode, the fixed-size type `UncertainN`, or a `no_std` build for microcontrollers.
