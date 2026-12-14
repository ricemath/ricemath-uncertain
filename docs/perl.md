# Math::RiceMath::Uncertain, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres. You then know how much paint or floor board to buy.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. The library works in Rust, and you can use it from other languages.

## Install

The dist `perl/` (`Math::RiceMath::Uncertain`) is in this repository. It is not on CPAN.
Use it from a checkout of the repository.

1. Install Perl 5.020 or newer. Any platform that runs Perl works.
2. Get a checkout of the repository.
3. Put `perl/lib` on the module path: `perl -Iperl/lib script.pl`.
4. Load the module in your script:

```perl
use Math::RiceMath::Uncertain qw(Uncertain erf);
```

The dist is plain Perl. It needs no compiler and no shared library. It needs no module outside the Perl core. Numbers are Perl native floating point (64 bit).

## Quick start

This program makes values, reads them, and calls some functions. Run it with `perl -Iperl/lib perl/examples/example.pl`.

```perl
package main;

use strict;
use warnings;
use Math::RiceMath::Uncertain
    qw(Uncertain UncertainN monte_carlo UncertainError covariance correlation erf);

my $x = Uncertain()->new( 2, 0.5 );

printf "x: nominal=%.1f std_dev=%.1f\n", $x->nominal(), $x->std_dev();

printf "covariance(x, x)=%.2f\n", covariance( $x, $x );

printf "correlation(x, x)=%.1f\n", correlation( $x, $x );

printf "erf(x): nominal=%.4f\n", erf($x)->nominal();

my $p = UncertainN()->input( 2, 0, 3, 0.1 );

my $q = UncertainN()->input( 2, 1, 4, 0.2 );

my $h = $p->hypot($q);

printf "hypot(p, q): nominal=%.1f std_dev=%.4f\n", $h->nominal(), $h->std_dev();

my $mc = monte_carlo( [$x], sub { my ($v) = @_; return 2 * $v->[0] }, 100, 7 );

printf "monte_carlo samples=%d\n", $mc->{samples};

eval { Uncertain()->new( 1, -1 ); 1 } or do {
    my $err = $@;
    if ( ref $err && $err->isa( UncertainError() ) ) {
        printf "error: %s: %s\n", $err->kind(), $err->message();
    }
};

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
x: nominal=2.0 std_dev=0.5
covariance(x, x)=0.25
correlation(x, x)=1.0
erf(x): nominal=0.9953
hypot(p, q): nominal=5.0 std_dev=0.1709
monte_carlo samples=100
error: InvalidStdDev: standard deviation must be nonnegative and not NaN
```

This program shows an error and how to catch it with `eval`:

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain UncertainError);

eval { Uncertain()->new( 1, -1 ); 1 } or do {
    my $err = $@;
    if ( ref $err && $err->isa( UncertainError() ) ) {
        printf "kind: %s\nmessage: %s\n", $err->kind(), $err->message();
    }
};
```

<!-- example output -->

```text
kind: InvalidStdDev
message: standard deviation must be nonnegative and not NaN
```

## Functions

A class name function returns the class name as a string. Call methods on that name, for example `Uncertain()->new(2, 0.5)`.
Each section below has its own example. Notes on the other names are after the sections.

- [`Uncertain::new`](#uncertainnew)
- [`Uncertain::exact`](#uncertainexact)
- [`Uncertain::nominal`](#uncertainnominal)
- [`Uncertain::std_dev`](#uncertainstd_dev)
- [`Uncertain::variance`](#uncertainvariance)
- [`Uncertain::derivatives`](#uncertainderivatives)
- [`covariance`](#covariance)
- [`correlation`](#correlation)
- [`covariance_matrix`](#covariance_matrix)
- [`correlated_values`](#correlated_values)
- [`erf`](#erf)
- [`erfc`](#erfc)
- [`gamma`](#gamma)
- [`monte_carlo`](#monte_carlo)
- [`McResult::agrees_with`](#mcresultagrees_with)

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

### `Uncertain::new`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

- **Call:** `Uncertain()->new($nominal, $std_dev)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nominal` | number | any | the best guess | any number |
| `std_dev` | number | same as `nominal` | the uncertainty | zero or more, not NaN |

- **Result:** An `Uncertain` object. It is independent of all other values.
- **Errors:**

- `InvalidStdDev`: `std_dev` is negative or NaN. Give a `std_dev` of zero or more.
- `VarIdExhausted`: all input identities are used. Start a new process.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain);

my $x = Uncertain()->new( 4.00, 0.02 );
printf "%.2f +- %.2f\n", $x->nominal(), $x->std_dev();
```

<!-- example output -->

```text
4.00 +- 0.02
```

- **Method:** It stores the value and gives it a new identity with derivative 1.

### `Uncertain::exact`

**In plain words:** Makes a constant for a fixed-size calculation.

- **Call:** `Uncertain()->exact($value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | number | any | the exact number | any number, also infinity and NaN |

- **Result:** An `Uncertain` object with uncertainty zero.
- **Errors:**

None. This function does not fail.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain);

my $k = Uncertain()->exact(2.54);
printf "%.2f +- %.2f\n", $k->nominal(), $k->std_dev();
```

<!-- example output -->

```text
2.54 +- 0.00
```

- **Method:** It stores the value with no input identity.

### `Uncertain::nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

- **Call:** `$x->nominal()`
- **Inputs:**

None. Call the method on a value.

- **Result:** A number, in the unit of the value. The best guess.
- **Errors:**

None. This method does not fail.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain);

my $x = Uncertain()->new( 4.00, 0.02 );
printf "%.4f\n", $x->nominal();
```

<!-- example output -->

```text
4.0000
```

- **Method:** It returns the stored value.

### `Uncertain::std_dev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

- **Call:** `$x->std_dev()`
- **Inputs:**

None. Call the method on a value.

- **Result:** A number, in the unit of the value. The standard deviation. It is zero or more, or NaN if an input was NaN.
- **Errors:**

None. This method does not fail.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain);

my $x = Uncertain()->new( 4.00, 0.02 );
printf "%.4f\n", $x->std_dev();
```

<!-- example output -->

```text
0.0200
```

- **Method:** It combines the stored derivatives with the input uncertainties, as a square root of a sum of squares.

### `Uncertain::variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

- **Call:** `$x->variance()`
- **Inputs:**

None. Call the method on a value.

- **Result:** A number, in the square of the unit of the value. The variance.
- **Errors:**

None. This method does not fail.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain);

my $x = Uncertain()->new( 4.00, 0.02 );
printf "%.4f\n", $x->variance();
```

<!-- example output -->

```text
0.0004
```

- **Method:** It is the covariance of the value with itself.

### `Uncertain::derivatives`

**In plain words:** Tells you which inputs a value depends on, and how strongly. Use it to find which input adds most to the uncertainty.

- **Call:** `$x->derivatives()`
- **Inputs:**

None. Call the method on a value.

- **Result:** An array reference of pairs. Each pair is `[ $var_id, $slope ]`: an input identity (a `VarId` object) and the slope of the value for that input.
- **Errors:**

None. This method does not fail.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain);

my $x = Uncertain()->new( 4.00, 0.02 );
printf "inputs: %d, slope: %.1f\n", scalar @{ $x->derivatives() }, $x->derivatives()->[0][1];
```

<!-- example output -->

```text
inputs: 1, slope: 1.0
```

- **Method:** It returns the stored first-order derivatives.

### `covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

- **Call:** `covariance($a, $b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Uncertain` | any | first value | none |
| `b` | `Uncertain` | any | second value | none |

- **Result:** A number, in the unit of `a` times the unit of `b`.
- **Errors:**

None. A NaN input gives NaN.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain covariance);

my $x = Uncertain()->new( 2, 0.5 );
printf "%.2f\n", covariance( $x, $x );
```

<!-- example output -->

```text
0.25
```

- **Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### `correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

- **Call:** `correlation($a, $b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Uncertain` | any | first value | none |
| `b` | `Uncertain` | any | second value | none |

- **Result:** A number from -1 to 1. It has no unit.
- **Errors:**

None. A value with zero uncertainty gives NaN.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain correlation);

my $x = Uncertain()->new( 2, 0.5 );
my $k = Uncertain()->exact(3);
printf "%.1f\n", correlation( $x, $x );
printf "%s\n", correlation( $x, $k );
```

<!-- example output -->

```text
1.0
NaN
```

- **Method:** It divides the covariance by the product of the two standard deviations.

### `covariance_matrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

- **Call:** `covariance_matrix($values)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `values` | array reference of `Uncertain` | any | the values to compare | can be empty |

- **Result:** An array reference of rows. It has one row and one column for each value.
- **Errors:**

None. This function does not fail.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain covariance_matrix);

my $x = Uncertain()->new( 2, 0.5 );
my $y = Uncertain()->new( 1, 0.1 );
my $m = covariance_matrix( [ $x, $y ] );
printf "%.2f %.2f\n%.2f %.2f\n", @{ $m->[0] }, @{ $m->[1] };
```

<!-- example output -->

```text
0.25 0.00
0.00 0.01
```

- **Method:** It finds the covariance of each pair.

### `correlated_values`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

- **Call:** `correlated_values($nominals, $cov)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nominals` | array reference of numbers | any | the best guesses | any numbers |
| `cov` | array reference of rows | square of the unit | covariance table | as wide as `nominals`, symmetric, positive semidefinite |

- **Result:** An array reference of `Uncertain` objects, one for each nominal.
- **Errors:**

- `DimensionMismatch`: the table has the wrong size. Make it as wide as `nominals`.
- `NonFiniteCovariance`: an entry is not finite. Remove infinity and NaN.
- `NotSymmetric`: the table is not symmetric. Make entry `[i][j]` equal to entry `[j][i]`.
- `NotPositiveSemidefinite`: a direction has a negative spread. Correct the table.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain correlated_values correlation);

my $v = correlated_values( [ 1, 2 ], [ [ 0.04, 0.01 ], [ 0.01, 0.09 ] ] );
printf "%.2f %.2f\n", $v->[0]->std_dev(), $v->[1]->std_dev();
printf "%.4f\n", correlation( $v->[0], $v->[1] );
eval { correlated_values( [ 1, 2 ], [ [1] ] ); 1 } or print "error: ", $@->kind(), "\n";
```

<!-- example output -->

```text
0.20 0.30
0.1667
error: DimensionMismatch
```

- **Method:** It splits the table with a Cholesky factorisation and builds each value from shared base inputs.

### `erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

- **Call:** `erf($value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | `Uncertain` | none | the input | any real number |

- **Result:** An `Uncertain` object.
- **Errors:**

None. Outside the limits, the result is NaN or infinite. No error is given.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain erf);

my $x = Uncertain()->new( 2, 0.5 );
my $r = erf($x);
printf "%.4f +- %.4f\n", $r->nominal(), $r->std_dev();
```

<!-- example output -->

```text
0.9953 +- 0.0103
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

- **Call:** `erfc($value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | `Uncertain` | none | the input | any real number |

- **Result:** An `Uncertain` object.
- **Errors:**

None. Outside the limits, the result is NaN or infinite. No error is given.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain erfc);

my $x = Uncertain()->new( 2, 0.5 );
my $r = erfc($x);
printf "%.4f +- %.4f\n", $r->nominal(), $r->std_dev();
```

<!-- example output -->

```text
0.0047 +- 0.0103
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

- **Call:** `gamma($value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | `Uncertain` | none | the input | not zero and not a negative whole number |

- **Result:** An `Uncertain` object.
- **Errors:**

None. Outside the limits, the result is NaN or infinite. No error is given.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain gamma);

my $x = Uncertain()->new( 2, 0.5 );
my $r = gamma($x);
printf "%.4f +- %.4f\n", $r->nominal(), $r->std_dev();
```

<!-- example output -->

```text
1.0000 +- 0.2114
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `monte_carlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

- **Call:** `monte_carlo($inputs, $f, $samples, $seed)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `inputs` | array reference of `Uncertain` | any | the uncertain inputs | can be empty |
| `f` | code reference | any | your formula. It takes an array reference of numbers and returns one number | none |
| `samples` | integer | count | how many tries | 2 or more |
| `seed` | unsigned integer | none | start of the random numbers | the same seed gives the same result |

- **Result:** A `McResult` object with the fields `samples`, `mean`, `std_dev`, `low` (the 2.5 % point) and `high` (the 97.5 % point).
- **Errors:**

None. When `samples` is 0, or the covariance of the inputs cannot be factored, all fields but `samples` are NaN.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain monte_carlo);

my $x = Uncertain()->new( 2, 0.5 );
my $mc = monte_carlo( [$x], sub { my ($v) = @_; return 2 * $v->[0] }, 1000, 7 );
printf "samples=%d mean=%.1f\n", $mc->{samples}, $mc->{mean};
```

<!-- example output -->

```text
samples=1000 mean=4.0
```

- **Method:** It draws from a normal distribution with the covariance of the inputs, and summarises the results of your function.

### `McResult::agrees_with`

**In plain words:** Tells you if the quick method and the Monte Carlo method give the same spread. Use it after `monte_carlo`.

- **Call:** `$mc->agrees_with($linear, $rel_tol)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `linear` | `Uncertain` | same as the result | the result of the quick method | none |
| `rel_tol` | number | fraction of the Monte Carlo spread | the allowed difference | zero or more, not NaN |

- **Result:** `1` (true) or an empty string (false).
- **Errors:**

None. The result is false when a value or the tolerance is NaN.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain monte_carlo);

my $x = Uncertain()->new( 2, 0.5 );
my $mc = monte_carlo( [$x], sub { my ($v) = @_; return 2 * $v->[0] }, 1000, 7 );
my $linear = Uncertain()->new( 4, 1.0 );
print $mc->agrees_with( $linear, 0.5 ) ? "yes\n" : "no\n";
```

<!-- example output -->

```text
yes
```

- **Method:** It compares the two standard deviations, and the two means, within the tolerance.

### Other names

- `UncertainN`: class name of the fixed indexed-input type. Methods: `input(n, index, nominal, std_dev)`, `exact(n, value)`, `correlated(nominals, cov)`, `nominal`, `derivatives`, `std_dev`, `variance`, `covariance(other)`, `correlation(other)`, `add`, `sub`, `mul`, `div`, `neg`, `pow`, `powf`, `powi`, `log`, `hypot`, `atan2` and the unary functions. Invalid constructors return `undef`.
- `McResult`: class name of the Monte Carlo summary.
- `VarId`: class name of the input identity. `new` allocates an unsigned `value`.
- `UncertainError`: class name of the error base class.

## Errors

A bad input dies with an object of `Math::RiceMath::Uncertain::Error` or a subclass. All of them have the base class named by `UncertainError()`. Catch the error with `eval`, then test it:

- `$err->isa( UncertainError() )` tells you that it is an error of this library.
- `$err->kind()` gives the variant name.
- `$err->message()` gives the text. The object also turns into this text when you print it.

The kinds are:

- `InvalidStdDev`: a standard deviation is negative or NaN.
- `DimensionMismatch`: the covariance table does not fit the nominals.
- `NonFiniteCovariance`: a covariance entry is infinity or NaN.
- `NotSymmetric`: the covariance table is not symmetric.
- `NotPositiveSemidefinite`: the covariance table has a negative spread.
- `VarIdExhausted`: all input identities are used.

## Number types

- All numbers are Perl native floating point numbers (64 bit, `f64`).
- A `seed` is an unsigned 64 bit integer.
- Perl has no single precision type here, so no function has a separate single precision form.
- A value in `UncertainN` also uses 64 bit numbers.

## Accuracy

The tests replay the reference rows of the Rust core and compare the Perl results with them. The Perl code does the same steps as the Rust code, so the results agree to the last digits of the 64 bit number. The Monte Carlo generator gives the same numbers for the same seed as the Rust one.

## Release notes

Newest first. Only changes that a Perl user can see are listed.

- Unreleased: the Perl dist `Math::RiceMath::Uncertain` is in the repository, with the functions that are listed on this page.
- 0.1.1 (2026-12-08): the Rust crate `ricemath-uncertain` is on crates.io. The Perl dist is not in a registry.
- 0.1.0 (2026-12-08): first release of the Rust crate. It has the `Uncertain` values, `UncertainN`, and the Monte Carlo check that the Perl dist follows.

The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

For maintainers. The dist is a pure-Perl port of the Rust crate. The tests use `Test2::V0` and replay the fixture rows of the Rust core.

To build the dist: `perl Makefile.PL`, `make distcheck`, `make dist` in a copy of `perl/`.

### Lint and tests



The gate (`tools/gate.sh`) runs these Perl steps:

- `perl -c` on every `.pm`, `.t`, `.pl` file and `Makefile.PL`, and `podchecker` on every `.pm`.
- `perlcritic` at severity 3 with `perl/.perlcriticrc`.
- `perltidy` with `perl/.perltidyrc`: the output must show no change.
- `prove -I perl/lib -r perl/t`.

Write a lint exception only in this form:

```text
## no critic (Policy::Name) -- reason
```
