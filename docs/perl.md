# Perl: setup, API and example

## Status

The dist `perl/` (`Math::RiceMath::Uncertain`) is not on CPAN. It is not published.
Use it from a checkout of this repository.

## Why this route

The dist is a pure-Perl port of the Rust crate. It needs no compiler and no shared library.
It has no run-time dependency outside the Perl core. The tests use `Test2::V0`.
Numbers are Perl native floating point (`f64`), and the tests replay the fixture rows of the
Rust core.

## Setup

1. Install Perl 5.020 or newer.
2. Put `perl/lib` on the module path: `perl -Iperl/lib script.pl`.
3. Load the module: `use Math::RiceMath::Uncertain qw(Uncertain erf);`.

To build the dist: `perl Makefile.PL`, `make distcheck`, `make dist` in a copy of `perl/`.

## API

Each name of `@EXPORT_OK` is listed. A class name function returns the class name as a string.
Call methods on that name, for example `Uncertain()->new(2, 0.5)`.

| Name | Arguments | Result |
| --- | --- | --- |
| `Uncertain` | none | Class name of the `f64` value type. Methods: `new(nominal, std_dev)`, `exact(value)`, `nominal`, `derivatives`, `std_dev`, `variance`. |
| `UncertainN` | none | Class name of the fixed indexed-input type. Methods: `input(n, index, nominal, std_dev)`, `exact(n, value)`, `correlated(nominals, cov)`, `nominal`, `derivatives`, `std_dev`, `variance`, `covariance(other)`, `correlation(other)`, `add`, `sub`, `mul`, `div`, `neg`, `pow`, `powf`, `powi`, `log`, `hypot`, `atan2` and the unary functions. Invalid constructors return `undef`. |
| `McResult` | none | Class name of the Monte Carlo summary. Fields: `samples`, `mean`, `std_dev`, `low`, `high`. Method: `agrees_with(linear, rel_tol)`. |
| `monte_carlo` | `inputs` (array reference), `f` (code reference that takes an array reference), `samples`, `seed` | An `McResult`. Fields are NaN for no samples or an invalid covariance. |
| `VarId` | none | Class name of the input identity. `new` allocates an unsigned `value`. |
| `UncertainError` | none | Class name of the error base class. |
| `covariance` | `a`, `b` | Sum of the shared variance as a number. |
| `correlation` | `a`, `b` | Normalised covariance; NaN when a deviation is zero. |
| `covariance_matrix` | `values` (array reference) | Array reference of rows with all pairs. |
| `correlated_values` | `nominals`, `cov` | Array reference of `Uncertain` values. Dies with an error object for a bad matrix. |
| `erf` | `value` | `Uncertain` with the slope of `erf`. |
| `erfc` | `value` | `Uncertain` with the slope of `erfc`. |
| `gamma` | `value` | `Uncertain` with the slope of `gamma`. |

## Errors

A bad input dies with an object of `Math::RiceMath::Uncertain::Error` or a subclass. All of them
have the base class named by `UncertainError()`. Use `->isa` to test the class, `->kind` for the
variant name and `->message` for the text. The object stringifies to the message. The kinds are
`InvalidStdDev`, `DimensionMismatch`, `NonFiniteCovariance`, `NotSymmetric`,
`NotPositiveSemidefinite` and `VarIdExhausted`.

## Lint and tests

The gate (`tools/gate.sh`) runs these Perl steps:

- `perl -c` on every `.pm`, `.t`, `.pl` file and `Makefile.PL`, and `podchecker` on every `.pm`.
- `perlcritic` at severity 3 with `perl/.perlcriticrc`.
- `perltidy` with `perl/.perltidyrc`: the output must show no change.
- `prove -I perl/lib -r perl/t`.

Write a lint exception only in this form:

```text
## no critic (Policy::Name) -- reason
```

## Example

The script is `perl/examples/example.pl`. Run it with `perl -Iperl/lib perl/examples/example.pl`.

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
