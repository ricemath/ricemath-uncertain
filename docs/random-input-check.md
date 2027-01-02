# Random C input check

The gate draws 200 new cases per supported C function and writes a table for later
language and independent-calculation checks. This is a comparison of number forms,
not an independent oracle for the Rust formulas. The present C API exposes owned
uncertainty handles rather than by-value uncertain structures. The tool creates
independent handles for inputs, reads nominal values and standard uncertainties,
and frees every temporary handle. It also draws scalar status/out functions.

Run after the offline C library build:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-uncertain-capi
python3 -I tools/random_check.py --self-test
python3 -I tools/random_check.py --table target/random.tsv
node tests/random_inputs.mjs
```

The first output line gives the seed. Without `RICEMATH_RANDOM_SEED`, the tool uses
`secrets.randbits(63)`. To repeat a failure, set the printed seed:

```sh
RICEMATH_RANDOM_SEED=571 python3 -I tools/random_check.py --table target/repeat.tsv
```

The same seed, count, header, library, and input sources produce identical output
and identical table bytes. `--count N` changes the cases per function. `--library`
selects a shared C library; the default is
`target/release/libricemath_uncertain_capi.so`. The gate requires Python, the tool,
the C library, and a nonempty table. It never skips missing prerequisites.

## Input sources and inventory

`tools/random_inputs.d/ranges.tsv` takes precedence over the JSON `example` column
of `docs/number-forms.tsv` and `docs/number-forms/*.tsv`. A spec example is the last
fallback, when `spec/functions/NAME.yaml` exists. Its `example:` value must be an
inline JSON object or array, which is also valid YAML. Integer examples remain
unchanged. Real examples are multiplied by a log-uniform factor from 1/4 to 4.
Ranges specify `function`, `input`, `low`, `high`, and `kind` (`real`, `log`, or
`integer`), plus a reason and check. The current number-form lists have no examples,
so the explicit ranges supply the current scalar and handle inputs. They choose
finite interior domains, small sizes, and positive input uncertainties.

Header discovery classifies every prototype. Unsupported arrays, callbacks, text,
batches, and other structures have one reason per function in
`tools/random_inputs.d/not-drawn.tsv`; the tool checks that this inventory matches
the header exactly. Supported functions without input sources are named and counted
as `no inputs: N`. There is no default invented example.

`tools/random_inputs.d/findings.tsv` records open faults with function, seed,
inputs, result, and expected result. The tool excludes those functions and prints
`open findings: N`. A new failure requires investigation; a limit or range must
never be changed to hide it. Small C-layer or generated-form faults should instead
be fixed with a regression test. No current finding is suppressed.

Each rejected C result is retried at most 20 times per case. A function that cannot
produce a valid case fails. Failure diagnostics give seed, function, inputs as
17-digit decimals and hexadecimal cells, results, difference, and limit. The last
failure line includes `repeat with RICEMATH_RANDOM_SEED=<seed>` and exit status is 1.
A successful last line is `random check: N cases, M functions, 0 failures`.

## Number-form limits

A form is compared with its plain function at the same nominal inputs. Float inputs
are rounded to single precision first. Rounded float results must match the bits of
the plain result rounded once; native floats use `F32_REL_LIMIT = 1e-4`. Uncertain
forms require identical nominal double bits and finite, nonnegative uncertainty.
Input standard uncertainties are the absolute nominal value times a log-uniform
factor from 10^-6 to 10^-2. Ratio draws use small integer numerators of magnitude at
most 1000 and denominators from 1 to 1000. Rounded ratio/integer forms require
identical double bits. Exact forms use `EXACT_REL_LIMIT = 1e-9` or
`EXACT_ABS_LIMIT = 1e-12`. These are named constants in the tool. The current C
header has no supported by-value float, ratio, or integer form variants; its float
formatting entry is text-producing and explicitly excluded. Stand-ins exercise
form comparisons without inventing absent C exports.

## Table format

The first line is `# seed N`. Each later line contains the C name without
`rm_uncertain_`, its inputs in declaration order, and its result, separated by tabs.
There is no header row and no platform-dependent decimal float text.

| Cell | Meaning |
|---|---|
| `d:` and 16 hexadecimal digits | IEEE double bits, most significant byte first |
| `f:` and 8 hexadecimal digits | IEEE single bits, most significant byte first |
| `i:` and a decimal integer | Integer value |
| `r:num/den` | Ratio numerator and denominator |
| `u:d:…,d:…` | Nominal double and standard uncertainty double |

Plain functions and supported forms both produce rows. The seed line alone is not
a case. Scratch tables remain under the gate work directory and are not fixtures.

## Reference mode (part 1)

`python3 -I tools/random_check.py --reference` draws new inputs for each function that has a line in
`tools/random_reference.d/PROGRAM.tsv` and compares the Rust result with the mpmath result at 50
digits. Columns: function, program file, callable, order of the arguments, relative limit, absolute
limit (used when the reference result is 0), where the limit comes from. The limit is the limit of
the stored-table test. A line with the callable `none` gives the reason why a function has no
independent calculation. The programs of tools/oracle/ are imported as modules and write no file.
Without mpmath 1.3.0 the run prints `MISSING TOOL: mpmath (version 1.3.0)` and exits 1. A real fault
goes to `tools/random_inputs.d/findings.tsv`; the tool leaves that function out and counts it.
Part 1 covers compare_math_routes (math and arithmetic functions); the programs that take arrays
have `none` lines. Known: with mpmath 1.3.0, gen_fit.py and gen_propagation.py write the last digit
of some values and the date differently from the stored tables (they came from another mpmath).

## Reference mode (part 2)

`--reference --complete` also fails for each drawn function that has no line in
`tools/random_reference.d/` (a reference or `none` with the reason). The gate runs it.
The programs gen_route_o, gen_route_o_math, gen_route_x, gen_route_x_math, route_o_math_eval,
verify_math_oracles and write_math_report already have `if __name__ == "__main__":`, so the tool
imports them and no file is written. Their math functions are in `compare_math_routes.tsv`
(same `evaluate` of route_o_math_eval); the handle functions without a closed form are in
`gen_route_o.tsv` as `none`.
Counts with a seed of 5 and 3 cases: reference 36, none 43 (32 of part 1, 11 of part 2), open findings 0.
