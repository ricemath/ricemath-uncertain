# Math::RiceMath::Uncertain, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres. You then know how much paint or floor board to buy.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. The library works in Rust, and you can use it from other languages.

## Install

Perl needs no registry for this module. The module is in this repository. It is not on CPAN.

1. Install Perl 5.020 or newer. The module is pure Perl. It needs no compiler and no shared library. It runs on each platform that runs Perl.
2. Get a copy of the repository: `git clone https://github.com/ricemath/ricemath-uncertain`.
3. Put `perl/lib` on the module path: `perl -Iperl/lib script.pl`.
4. Load the module with this line:

```perl
use Math::RiceMath::Uncertain qw(Uncertain UncertainN erf);
```

The module uses only modules of the Perl core. The tests use `Test2::V0`.

## Quick start

A program that gets a result:

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain);

my $length = Uncertain()->new( 4.00, 0.02 );
printf "length: %.2f +- %.2f\n", $length->nominal(), $length->std_dev();
```

Printed result:

```text
length: 4.00 +- 0.02
```

A program that shows an error:

```perl
use strict;
use warnings;
use Math::RiceMath::Uncertain qw(Uncertain UncertainError);

eval { Uncertain()->new( 1, -1 ); 1 } or do {
    my $err = $@;
    if ( ref $err && $err->isa( UncertainError() ) ) {
        printf "error: %s: %s\n", $err->kind(), $err->message();
    }
};
```

Printed result:

```text
error: InvalidStdDev: standard deviation must be nonnegative and not NaN
```

## Functions

A name such as `Uncertain` is a function that gives a class name. Call methods on that name, for example `Uncertain()->new(2, 0.5)`. A value of `Uncertain` has no math methods. Use `UncertainN` for math on values, and use the functions `erf`, `erfc` and `gamma` on `Uncertain`. Batch functions (`add_batch`, `sub_batch`, `mul_batch`, `div_batch`, `covariance_batch`, `variance_batch`, `batch_kernel`) are not in the Perl module.

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

| Name | What it does |
| --- | --- |
| [`Uncertain->new`](#uncertain-new) | Makes a measured value from your best guess and its uncertainty. |
| [`Uncertain->exact`](#uncertain-exact) | Makes a constant for a fixed-size calculation. |
| [`nominal`](#nominal) | Tells you the best guess of a value. |
| [`std_dev`](#std_dev) | Tells you how uncertain a value is. |
| [`variance`](#variance) | Tells you the spread of a value as a squared number. |
| [`derivatives`](#derivatives) | Tells you which inputs a value depends on, and how strongly. |
| [`covariance`](#covariance) | Tells you how much two results move together. |
| [`correlation`](#correlation) | Tells you how strongly two results move together, as a number from -1 to 1. |
| [`covariance_matrix`](#covariance_matrix) | Gives a table of how every pair in a list of results moves together. |
| [`correlated_values`](#correlated_values) | Makes a set of measured values that you know move together. |
| [`erf`](#erf) | Finds the error function, which gives the chance that a normal measurement falls within a range. |
| [`erfc`](#erfc) | Finds the complementary error function, which is one minus the error function. |
| [`gamma`](#gamma) | Finds the gamma function, which extends the factorial to real numbers. |
| [`UncertainN->input`](#uncertainn-input) | Makes a measured value for a fixed-size calculation. |
| [`UncertainN->exact`](#uncertainn-exact) | Makes a constant for a fixed-size calculation. |
| [`UncertainN->correlated`](#uncertainn-correlated) | Makes a set of fixed-size values that move together, from a covariance table. |
| [`UncertainN->nominal`](#uncertainn-nominal) | Tells you the best guess of a value. |
| [`UncertainN->std_dev`](#uncertainn-std_dev) | Tells you how uncertain a value is. |
| [`UncertainN->variance`](#uncertainn-variance) | Tells you the spread of a value as a squared number. |
| [`UncertainN->derivatives`](#uncertainn-derivatives) | Tells you which inputs a value depends on, and how strongly. |
| [`UncertainN->covariance`](#uncertainn-covariance) | Tells you how much two results move together. |
| [`UncertainN->correlation`](#uncertainn-correlation) | Tells you how strongly two results move together, as a number from -1 to 1. |
| [`UncertainN->add`](#uncertainn-add) | Adds two values. |
| [`UncertainN->sub`](#uncertainn-sub) | Subtracts one value from another. |
| [`UncertainN->mul`](#uncertainn-mul) | Multiplies two values. |
| [`UncertainN->div`](#uncertainn-div) | Divides one value by another. |
| [`UncertainN->pow`](#uncertainn-pow) | Raises one uncertain value to the power of another uncertain value. |
| [`UncertainN->hypot`](#uncertainn-hypot) | Finds the length of the long side of a right triangle from the two short sides. |
| [`UncertainN->atan2`](#uncertainn-atan2) | Finds the angle of a point from its two coordinates. |
| [`UncertainN->neg`](#uncertainn-neg) | Changes the sign of a value. |
| [`UncertainN->powi`](#uncertainn-powi) | Raises a value to a whole-number power. |
| [`UncertainN->powf`](#uncertainn-powf) | Raises a value to a fixed real power. |
| [`UncertainN->log`](#uncertainn-log) | Takes the logarithm of a value to a base that you choose. |
| [`UncertainN->exp`](#uncertainn-exp) | Finds e raised to the value. |
| [`UncertainN->exp2`](#uncertainn-exp2) | Finds 2 raised to the value. |
| [`UncertainN->exp_m1`](#uncertainn-exp_m1) | Finds e raised to the value, minus 1, exact for small values. |
| [`UncertainN->ln`](#uncertainn-ln) | Finds the natural logarithm of the value. |
| [`UncertainN->ln_1p`](#uncertainn-ln_1p) | Finds the natural logarithm of 1 plus the value, exact for small values. |
| [`UncertainN->log10`](#uncertainn-log10) | Finds the logarithm to base 10 of the value. |
| [`UncertainN->log2`](#uncertainn-log2) | Finds the logarithm to base 2 of the value. |
| [`UncertainN->sqrt`](#uncertainn-sqrt) | Finds the square root of the value. |
| [`UncertainN->cbrt`](#uncertainn-cbrt) | Finds the cube root of the value. |
| [`UncertainN->sin`](#uncertainn-sin) | Finds the sine of an angle. |
| [`UncertainN->cos`](#uncertainn-cos) | Finds the cosine of an angle. |
| [`UncertainN->tan`](#uncertainn-tan) | Finds the tangent of an angle. |
| [`UncertainN->asin`](#uncertainn-asin) | Finds the angle whose sine is the value. |
| [`UncertainN->acos`](#uncertainn-acos) | Finds the angle whose cosine is the value. |
| [`UncertainN->atan`](#uncertainn-atan) | Finds the angle whose tangent is the value. |
| [`UncertainN->sinh`](#uncertainn-sinh) | Finds the hyperbolic sine of the value. |
| [`UncertainN->cosh`](#uncertainn-cosh) | Finds the hyperbolic cosine of the value. |
| [`UncertainN->tanh`](#uncertainn-tanh) | Finds the hyperbolic tangent of the value. |
| [`UncertainN->asinh`](#uncertainn-asinh) | Finds the inverse hyperbolic sine of the value. |
| [`UncertainN->acosh`](#uncertainn-acosh) | Finds the inverse hyperbolic cosine of the value. |
| [`UncertainN->atanh`](#uncertainn-atanh) | Finds the inverse hyperbolic tangent of the value. |
| [`UncertainN->abs`](#uncertainn-abs) | Gives the size of a value and drops its sign. |
| [`UncertainN->erf`](#uncertainn-erf) | Finds the error function, which gives the chance that a normal measurement falls within a range. |
| [`UncertainN->erfc`](#uncertainn-erfc) | Finds the complementary error function, which is one minus the error function. |
| [`UncertainN->gamma`](#uncertainn-gamma) | Finds the gamma function, which extends the factorial to real numbers. |
| [`monte_carlo`](#monte_carlo) | Tries many random inputs through your formula. |
| [`McResult->agrees_with`](#mcresult-agrees_with) | Tells you if the quick method and the Monte Carlo method give the same spread. |

### `Uncertain->new`

- **In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.
- **Call:** `Uncertain()->new($nominal, $std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nominal` | number | same as the value | The best guess. | Finite for a useful result. |
  | `std_dev` | number | same as the value | The standard deviation of the input. | At least 0. NaN is not allowed. |

- **Result:** An `Uncertain` object (a blessed hash). It has a new independent input identity.
- **Errors:** `InvalidStdDev`: `std_dev` is below 0 or is NaN. Give a `std_dev` of 0 or more.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain);
  my $x = Uncertain()->new( 2, 0.5 );
  printf "%.1f %.1f\n", $x->nominal(), $x->std_dev();
  ```

  Printed result:

  ```text
  2.0 0.5
  ```

- **Method:** It stores the nominal value and one input with slope 1 and the given standard deviation.

### `Uncertain->exact`

- **In plain words:** Makes a constant for a fixed-size calculation.
- **Call:** `Uncertain()->exact($value)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `value` | number | same as the value | The constant. | Finite for a useful result. |

- **Result:** An `Uncertain` object with no inputs. Its standard deviation is 0.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain);
  my $k = Uncertain()->exact(3);
  printf "%.1f %.1f\n", $k->nominal(), $k->std_dev();
  ```

  Printed result:

  ```text
  3.0 0.0
  ```

- **Method:** It stores the value with an empty list of inputs.

### `nominal`

- **In plain words:** Tells you the best guess of a value. Use it when you want the plain number.
- **Call:** `$value->nominal()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `Uncertain` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A number: the best guess, in the unit of the value.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain);
  my $x = Uncertain()->new( 2, 0.5 );
  printf "%.1f\n", $x->nominal();
  ```

  Printed result:

  ```text
  2.0
  ```

- **Method:** It returns the stored nominal value.

### `std_dev`

- **In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.
- **Call:** `$value->std_dev()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `Uncertain` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A number at least 0: the standard deviation, in the unit of the value.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain);
  my $x = Uncertain()->new( 2, 0.5 );
  printf "%.1f\n", $x->std_dev();
  ```

  Printed result:

  ```text
  0.5
  ```

- **Method:** It takes the square root of the variance.

### `variance`

- **In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.
- **Call:** `$value->variance()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `Uncertain` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A number at least 0: the variance, in the square of the unit of the value.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain);
  my $x = Uncertain()->new( 2, 0.5 );
  printf "%.2f\n", $x->variance();
  ```

  Printed result:

  ```text
  0.25
  ```

- **Method:** It gives the covariance of the value with itself.

### `derivatives`

- **In plain words:** Tells you which inputs a value depends on, and how strongly. Use it to find which input adds most to the uncertainty.
- **Call:** `$value->derivatives()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `Uncertain` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** An array reference. Each item is a pair `[$var_id, $slope]`. `$var_id` is a `VarId` object. `$slope` is the change of the value for a change of 1 in that input.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain);
  my $x = Uncertain()->new( 2, 0.5 );
  my $y = $x->derivatives();
  printf "%d input, slope %.1f\n", scalar @{$y}, $y->[0][1];
  ```

  Printed result:

  ```text
  1 input, slope 1.0
  ```

- **Method:** It returns the stored list of inputs and slopes.

### `covariance`

- **In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.
- **Call:** `covariance($a, $b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `Uncertain` | same as the value | The first value. | An object. |
  | `b` | `Uncertain` | same as the value | The second value. | An object. |

- **Result:** A number: the covariance, in the product of the two units.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain covariance);
  my $x = Uncertain()->new( 2, 0.5 );
  printf "%.2f\n", covariance( $x, $x );
  ```

  Printed result:

  ```text
  0.25
  ```

- **Method:** It sums, over the inputs that both values share, slope a times slope b times the variance of the input.

### `correlation`

- **In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.
- **Call:** `correlation($a, $b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `Uncertain` | same as the value | The first value. | An object. |
  | `b` | `Uncertain` | same as the value | The second value. | An object. |

- **Result:** A number from -1 to 1, with no unit. It is NaN when a standard deviation is 0.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain correlation);
  my $x = Uncertain()->new( 2, 0.5 );
  my $z = Uncertain()->exact(1);
  printf "%.1f %s\n", correlation( $x, $x ), correlation( $x, $z );
  ```

  Printed result:

  ```text
  1.0 NaN
  ```

- **Method:** It divides the covariance by the two standard deviations.

### `covariance_matrix`

- **In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.
- **Call:** `covariance_matrix($values)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | array reference of `Uncertain` | same as the values | The values to compare. | Any length, also empty. |

- **Result:** An array reference of rows. Row i, item j is the covariance of value i and value j.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain covariance_matrix);
  my $x = Uncertain()->new( 2, 0.5 );
  my $m = covariance_matrix( [ $x, $x ] );
  printf "%.2f %.2f\n", $m->[0][0], $m->[1][0];
  ```

  Printed result:

  ```text
  0.25 0.25
  ```

- **Method:** It calls `covariance` for each pair.

### `correlated_values`

- **In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.
- **Call:** `correlated_values($nominals, $cov)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nominals` | array reference of numbers | any | The best guess of each value. | Length n. |
  | `cov` | array reference of n rows of n numbers | square of the unit | The covariance table. | Square, symmetric, finite and positive semidefinite. |

- **Result:** An array reference of n `Uncertain` objects that move together as `cov` says.
- **Errors:** `DimensionMismatch`: `cov` is not n by n. `NonFiniteCovariance`: an entry is NaN or infinite. `NotSymmetric`: the table is not symmetric. `NotPositiveSemidefinite`: a direction has a negative spread. `VarIdExhausted`: no new input identity is left. Correct the table.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain correlated_values covariance);
  my $v = correlated_values( [ 1, 2 ], [ [ 1, 0.5 ], [ 0.5, 1 ] ] );
  printf "%.2f\n", covariance( $v->[0], $v->[1] );
  ```

  Printed result:

  ```text
  0.50
  ```

- **Method:** It splits the table with the Cholesky method (a way to split a covariance table into a triangle) and makes each value from one row.

### `erf`

- **In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.
- **Call:** `erf($value)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `value` | `Uncertain` | none | The input value. | An object. Outside the domain of the function the result is NaN or infinite. |

- **Result:** An `Uncertain` object. Its nominal value is the function at the input. Its slope is the slope of the function times the slope of the input.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain erf);
  my $x = Uncertain()->new( 2, 0.5 );
  printf "%.4f %.4f\n", erf($x)->nominal(), erf($x)->std_dev();
  ```

  Printed result:

  ```text
  0.9953 0.0103
  ```

- **Method:** The derivative is 2/sqrt(pi) times exp(-x squared).

### `erfc`

- **In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.
- **Call:** `erfc($value)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `value` | `Uncertain` | none | The input value. | An object. Outside the domain of the function the result is NaN or infinite. |

- **Result:** An `Uncertain` object. Its nominal value is the function at the input. Its slope is the slope of the function times the slope of the input.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain erfc);
  my $x = Uncertain()->new( 2, 0.5 );
  printf "%.4f %.4f\n", erfc($x)->nominal(), erfc($x)->std_dev();
  ```

  Printed result:

  ```text
  0.0047 0.0103
  ```

- **Method:** The derivative is minus 2/sqrt(pi) times exp(-x squared).

### `gamma`

- **In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.
- **Call:** `gamma($value)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `value` | `Uncertain` | none | The input value. | An object. Outside the domain of the function the result is NaN or infinite. |

- **Result:** An `Uncertain` object. Its nominal value is the function at the input. Its slope is the slope of the function times the slope of the input.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain gamma);
  my $x = Uncertain()->new( 2, 0.5 );
  printf "%.4f %.4f\n", gamma($x)->nominal(), gamma($x)->std_dev();
  ```

  Printed result:

  ```text
  1.0000 0.2114
  ```

- **Method:** The derivative is gamma(x) times digamma(x).

### `UncertainN->input`

- **In plain words:** Makes a measured value for a fixed-size calculation. Use it for each input that you measured.
- **Call:** `UncertainN()->input($n, $index, $nominal, $std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | integer | none | The number of inputs of the whole calculation. | At least 1. |
  | `index` | integer | none | Which input this value is. | 0 to n - 1. |
  | `nominal` | number | same as the value | The best guess. | Finite for a useful result. |
  | `std_dev` | number | same as the value | The standard deviation of the input. | At least 0. NaN is not allowed. |

- **Result:** An `UncertainN` object, or `undef` when an argument is bad.
- **Errors:** No exception. `undef` comes back when `index` is out of range or `std_dev` is below 0 or NaN. Correct the argument.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  printf "%.1f %.1f\n", $p->nominal(), $p->std_dev();
  print defined UncertainN()->input( 2, 2, 3, 0.1 ) ? "object" : "undef", "\n";
  ```

  Printed result:

  ```text
  3.0 0.1
  undef
  ```

- **Method:** It makes a constant and sets the slope of input `index` to 1.

### `UncertainN->exact`

- **In plain words:** Makes a constant for a fixed-size calculation.
- **Call:** `UncertainN()->exact($n, $value)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | integer | none | The number of inputs of the whole calculation. | At least 1. |
  | `value` | number | same as the value | The constant. | Finite for a useful result. |

- **Result:** An `UncertainN` object with all slopes 0.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $k = UncertainN()->exact( 2, 5 );
  printf "%.1f %.1f\n", $k->nominal(), $k->std_dev();
  ```

  Printed result:

  ```text
  5.0 0.0
  ```

- **Method:** It stores the value with n slopes of 0.

### `UncertainN->correlated`

- **In plain words:** Makes a set of fixed-size values that move together, from a covariance table.
- **Call:** `UncertainN()->correlated($nominals, $cov)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nominals` | array reference of numbers | any | The best guess of each value. | Length n. |
  | `cov` | array reference of n rows of n numbers | square of the unit | The covariance table. | Square, symmetric, finite and positive semidefinite. |

- **Result:** An array reference of n `UncertainN` objects, or `undef` when the table is bad.
- **Errors:** No exception. `undef` comes back when the table has the wrong size or is not a valid covariance table. Correct the table.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $v = UncertainN()->correlated( [ 1, 2 ], [ [ 1, 0.5 ], [ 0.5, 1 ] ] );
  printf "%.2f\n", $v->[0]->covariance( $v->[1] );
  ```

  Printed result:

  ```text
  0.50
  ```

- **Method:** It splits the table with the Cholesky method.

### `UncertainN->nominal`

- **In plain words:** Tells you the best guess of a value. Use it when you want the plain number.
- **Call:** `$value->nominal()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A number: the best guess, in the unit of the value.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  printf "%.2f\n", $p->nominal();
  ```

  Printed result:

  ```text
  3.00
  ```

- **Method:** It uses the stored slopes and input deviations.

### `UncertainN->std_dev`

- **In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.
- **Call:** `$value->std_dev()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A number: the standard deviation, in the unit of the value.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  printf "%.2f\n", $p->std_dev();
  ```

  Printed result:

  ```text
  0.10
  ```

- **Method:** It uses the stored slopes and input deviations.

### `UncertainN->variance`

- **In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.
- **Call:** `$value->variance()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A number: the variance, in the unit of the value.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  printf "%.2f\n", $p->variance();
  ```

  Printed result:

  ```text
  0.01
  ```

- **Method:** It uses the stored slopes and input deviations.

### `UncertainN->derivatives`

- **In plain words:** Tells you which inputs a value depends on, and how strongly. Use it to find which input adds most to the uncertainty.
- **Call:** `$value->derivatives()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new array reference of n slopes, one for each input.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  my $d = $p->hypot($q)->derivatives();
  printf "%.1f %.1f\n", @{$d};
  ```

  Printed result:

  ```text
  0.6 0.8
  ```

- **Method:** It returns a copy of the stored slopes.

### `UncertainN->covariance`

- **In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.
- **Call:** `$a->covariance($b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |
  | `other` | `UncertainN` | same as the value | The second value. | Same n. |

- **Result:** A number: the covariance.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  printf "%.2f\n", $p->covariance($p);
  ```

  Printed result:

  ```text
  0.01
  ```

- **Method:** It sums slope a times slope b times the variance, over the inputs.

### `UncertainN->correlation`

- **In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.
- **Call:** `$a->correlation($b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |
  | `other` | `UncertainN` | same as the value | The second value. | Same n. |

- **Result:** A number from -1 to 1. It is NaN when a standard deviation is 0.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  printf "%.1f\n", $p->correlation($p);
  ```

  Printed result:

  ```text
  1.0
  ```

- **Method:** It divides the covariance by the two standard deviations.

### `UncertainN->add`

- **In plain words:** Adds two values.
- **Call:** `$a->add($b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |
  | `b` | `UncertainN` or number | same as the value | The second operand. A plain number counts as a constant. | Same n. |

- **Result:** A new `UncertainN` object. The inputs shared by both operands stay linked.
- **Errors:** No exception. A bad number gives NaN or infinity in the result.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  my $r = $p->add($q);
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  7.0000 0.2236
  ```

- **Method:** The slopes are 1 and 1. The standard deviation follows from the slopes.

### `UncertainN->sub`

- **In plain words:** Subtracts one value from another.
- **Call:** `$a->sub($b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |
  | `b` | `UncertainN` or number | same as the value | The second operand. A plain number counts as a constant. | Same n. |

- **Result:** A new `UncertainN` object. The inputs shared by both operands stay linked.
- **Errors:** No exception. A bad number gives NaN or infinity in the result.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  my $r = $p->sub($q);
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  -1.0000 0.2236
  ```

- **Method:** The slopes are 1 and -1. The standard deviation follows from the slopes.

### `UncertainN->mul`

- **In plain words:** Multiplies two values.
- **Call:** `$a->mul($b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |
  | `b` | `UncertainN` or number | same as the value | The second operand. A plain number counts as a constant. | Same n. |

- **Result:** A new `UncertainN` object. The inputs shared by both operands stay linked.
- **Errors:** No exception. A bad number gives NaN or infinity in the result.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  my $r = $p->mul($q);
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  12.0000 0.7211
  ```

- **Method:** The slopes are the other value. The standard deviation follows from the slopes.

### `UncertainN->div`

- **In plain words:** Divides one value by another.
- **Call:** `$a->div($b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |
  | `b` | `UncertainN` or number | same as the value | The second operand. A plain number counts as a constant. | Same n. |

- **Result:** A new `UncertainN` object. The inputs shared by both operands stay linked.
- **Errors:** No exception. A bad number gives NaN or infinity in the result.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  my $r = $p->div($q);
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.7500 0.0451
  ```

- **Method:** The slopes are 1/b and -a/b squared. The standard deviation follows from the slopes.

### `UncertainN->pow`

- **In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.
- **Call:** `$a->pow($b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |
  | `b` | `UncertainN` or number | same as the value | The second operand. A plain number counts as a constant. | Same n. |

- **Result:** A new `UncertainN` object. The inputs shared by both operands stay linked.
- **Errors:** No exception. A bad number gives NaN or infinity in the result.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  my $r = $p->pow($q);
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  81.0000 20.8181
  ```

- **Method:** The slopes are b times a to the power b - 1, and the result times ln a. The standard deviation follows from the slopes.

### `UncertainN->hypot`

- **In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.
- **Call:** `$a->hypot($b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |
  | `b` | `UncertainN` or number | same as the value | The second operand. A plain number counts as a constant. | Same n. |

- **Result:** A new `UncertainN` object. The inputs shared by both operands stay linked.
- **Errors:** No exception. A bad number gives NaN or infinity in the result.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  my $r = $p->hypot($q);
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  5.0000 0.1709
  ```

- **Method:** The slopes are a/h and b/h, with h the result. The standard deviation follows from the slopes.

### `UncertainN->atan2`

- **In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.
- **Call:** `$a->atan2($b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |
  | `b` | `UncertainN` or number | same as the value | The second operand. A plain number counts as a constant. | Same n. |

- **Result:** A new `UncertainN` object. The inputs shared by both operands stay linked.
- **Errors:** No exception. A bad number gives NaN or infinity in the result.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  my $r = $p->atan2($q);
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.6435 0.0288
  ```

- **Method:** The slopes are b/h squared and -a/h squared, with h the length from the two parts. The standard deviation follows from the slopes.

### `UncertainN->neg`

- **In plain words:** Changes the sign of a value.
- **Call:** `$a->neg()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` with the sign changed.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  my $r = $p->neg();
  printf "%.1f %.1f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  -3.0 0.1
  ```

- **Method:** The slope is -1.

### `UncertainN->powi`

- **In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.
- **Call:** `$a->powi($exponent)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |
  | `exponent` | integer | none | The power. | A fixed number, not an uncertain value. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A bad number gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  my $r = $p->powi(2);
  printf "%.1f %.2f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  9.0 0.60
  ```

- **Method:** The slope is exponent times x to the power exponent - 1.

### `UncertainN->powf`

- **In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.
- **Call:** `$a->powf($exponent)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |
  | `exponent` | number | none | The power. | A fixed number, not an uncertain value. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A bad number gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  my $r = $p->powf(2);
  printf "%.1f %.2f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  9.0 0.60
  ```

- **Method:** The slope is exponent times x to the power exponent - 1.

### `UncertainN->log`

- **In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.
- **Call:** `$a->log($base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |
  | `base` | number | none | The base. | Above 0 and not 1. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A bad base or a value of 0 or less gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $p = UncertainN()->input( 2, 0, 3, 0.1 );
  my $q = UncertainN()->input( 2, 1, 4, 0.2 );
  my $r = $p->log(10);
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.4771 0.0145
  ```

- **Method:** The slope is 1/(x ln base).

### `UncertainN->exp`

- **In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->exp()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->exp();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  1.6487 0.1649
  ```

- **Method:** The chain rule: the slope of the result is exp(x), times the slope of the input.

### `UncertainN->exp2`

- **In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->exp2()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->exp2();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  1.4142 0.0980
  ```

- **Method:** The chain rule: the slope of the result is exp2(x) times ln 2, times the slope of the input.

### `UncertainN->exp_m1`

- **In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->exp_m1()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->exp_m1();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.6487 0.1649
  ```

- **Method:** The chain rule: the slope of the result is exp(x), times the slope of the input.

### `UncertainN->ln`

- **In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->ln()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 2, 0.1 );
  my $r = $x->ln();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.6931 0.0500
  ```

- **Method:** The chain rule: the slope of the result is 1/x, times the slope of the input.

### `UncertainN->ln_1p`

- **In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->ln_1p()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->ln_1p();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.4055 0.0667
  ```

- **Method:** The chain rule: the slope of the result is 1/(1+x), times the slope of the input.

### `UncertainN->log10`

- **In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->log10()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 2, 0.1 );
  my $r = $x->log10();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.3010 0.0217
  ```

- **Method:** The chain rule: the slope of the result is 1/(x ln 10), times the slope of the input.

### `UncertainN->log2`

- **In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->log2()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 2, 0.1 );
  my $r = $x->log2();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  1.0000 0.0721
  ```

- **Method:** The chain rule: the slope of the result is 1/(x ln 2), times the slope of the input.

### `UncertainN->sqrt`

- **In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->sqrt()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 2, 0.1 );
  my $r = $x->sqrt();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  1.4142 0.0354
  ```

- **Method:** The chain rule: the slope of the result is 1/(2 sqrt(x)), times the slope of the input.

### `UncertainN->cbrt`

- **In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->cbrt()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 2, 0.1 );
  my $r = $x->cbrt();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  1.2599 0.0210
  ```

- **Method:** The chain rule: the slope of the result is 1/(3 cbrt(x) squared), times the slope of the input.

### `UncertainN->sin`

- **In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->sin()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->sin();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.4794 0.0878
  ```

- **Method:** The chain rule: the slope of the result is cos(x), times the slope of the input.

### `UncertainN->cos`

- **In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->cos()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->cos();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.8776 0.0479
  ```

- **Method:** The chain rule: the slope of the result is -sin(x), times the slope of the input.

### `UncertainN->tan`

- **In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->tan()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->tan();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.5463 0.1298
  ```

- **Method:** The chain rule: the slope of the result is 1/cos(x) squared, times the slope of the input.

### `UncertainN->asin`

- **In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->asin()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->asin();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.5236 0.1155
  ```

- **Method:** The chain rule: the slope of the result is 1/sqrt(1-x squared), times the slope of the input.

### `UncertainN->acos`

- **In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->acos()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->acos();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  1.0472 0.1155
  ```

- **Method:** The chain rule: the slope of the result is -1/sqrt(1-x squared), times the slope of the input.

### `UncertainN->atan`

- **In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->atan()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->atan();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.4636 0.0800
  ```

- **Method:** The chain rule: the slope of the result is 1/(1+x squared), times the slope of the input.

### `UncertainN->sinh`

- **In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->sinh()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->sinh();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.5211 0.1128
  ```

- **Method:** The chain rule: the slope of the result is cosh(x), times the slope of the input.

### `UncertainN->cosh`

- **In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->cosh()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->cosh();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  1.1276 0.0521
  ```

- **Method:** The chain rule: the slope of the result is sinh(x), times the slope of the input.

### `UncertainN->tanh`

- **In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->tanh()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->tanh();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.4621 0.0786
  ```

- **Method:** The chain rule: the slope of the result is 1 - tanh(x) squared, times the slope of the input.

### `UncertainN->asinh`

- **In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->asinh()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->asinh();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.4812 0.0894
  ```

- **Method:** The chain rule: the slope of the result is 1/sqrt(x squared+1), times the slope of the input.

### `UncertainN->acosh`

- **In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->acosh()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 2, 0.1 );
  my $r = $x->acosh();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  1.3170 0.0577
  ```

- **Method:** The chain rule: the slope of the result is 1/sqrt(x squared-1), times the slope of the input.

### `UncertainN->atanh`

- **In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->atanh()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->atanh();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.5493 0.1333
  ```

- **Method:** The chain rule: the slope of the result is 1/(1-x squared), times the slope of the input.

### `UncertainN->abs`

- **In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.
- **Call:** `$a->abs()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, -2, 0.1 );
  my $r = $x->abs();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  2.0000 0.1000
  ```

- **Method:** The chain rule: the slope of the result is the sign of x, times the slope of the input.

### `UncertainN->erf`

- **In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->erf()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->erf();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.5205 0.0879
  ```

- **Method:** The chain rule: the slope of the result is the slope of erf, times the slope of the input.

### `UncertainN->erfc`

- **In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->erfc()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 0.5, 0.1 );
  my $r = $x->erfc();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  0.4795 0.0879
  ```

- **Method:** The chain rule: the slope of the result is the slope of erfc, times the slope of the input.

### `UncertainN->gamma`

- **In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.
- **Call:** `$a->gamma()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `UncertainN` | same as the value | The value on which you call the method. | Must be an object of this class. |

- **Result:** A new `UncertainN` object.
- **Errors:** No exception. A value outside the domain gives NaN or infinity.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(UncertainN);
  my $x = UncertainN()->input( 1, 0, 2.5, 0.1 );
  my $r = $x->gamma();
  printf "%.4f %.4f\n", $r->nominal(), $r->std_dev();
  ```

  Printed result:

  ```text
  1.3293 0.0935
  ```

- **Method:** The chain rule: the slope of the result is the slope of gamma, times the slope of the input.

### `monte_carlo`

- **In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.
- **Call:** `monte_carlo($inputs, $f, $samples, $seed)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `inputs` | array reference of `Uncertain` | same as the values | The uncertain inputs. | Their covariance must be valid. |
  | `f` | code reference | none | Your formula. It gets an array reference of drawn numbers and returns one number. | Must return a number. |
  | `samples` | integer | none | How many draws. | 0 or more. |
  | `seed` | integer | none | Start of the random stream. | Unsigned 64-bit integer. |

- **Result:** An `McResult` object with the fields `samples`, `mean`, `std_dev`, `low` and `high`. `low` and `high` are the 2.5 % and 97.5 % points of the results. The fields are NaN when `samples` is 0 or the covariance is invalid.
- **Errors:** No exception from the function. Your code reference may die: the exception goes to you.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain monte_carlo);
  my $x = Uncertain()->new( 2, 0.3 );
  my $r = monte_carlo( [$x], sub { 3 * $_[0][0] }, 1000, 7 );
  printf "%d %.1f\n", $r->{samples}, $r->{mean};
  ```

  Printed result:

  ```text
  1000 6.0
  ```

- **Method:** It draws normal values with a seeded xoshiro256** generator and the Box-Muller method, and it takes the mean and spread of your formula.

### `McResult->agrees_with`

- **In plain words:** Tells you if the quick method and the Monte Carlo method give the same spread. Use it after `monte_carlo`.
- **Call:** `$result->agrees_with($linear, $rel_tol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `$self` | `McResult` | same as the value | The value on which you call the method. | Must be an object of this class. |
  | `linear` | `Uncertain` or `UncertainN` | same as the result | The result of the quick method. | An object. |
  | `rel_tol` | number | none | The largest allowed relative gap. | 0 or more. |

- **Result:** A true or false value.
- **Errors:** No error. The function never dies.
- **Example:**

  Code:

  ```perl
  use strict; use warnings;
  use Math::RiceMath::Uncertain qw(Uncertain monte_carlo);
  my $x = Uncertain()->new( 2, 0.3 );
  my $r = monte_carlo( [$x], sub { 3 * $_[0][0] }, 1000, 7 );
  my $y = Uncertain()->new( 6, 0.9 );
  print $r->agrees_with( $y, 0.1 ) ? "yes" : "no", "\n";
  ```

  Printed result:

  ```text
  yes
  ```

- **Method:** It tests that the two standard deviations differ by at most rel_tol times the Monte Carlo one.

## Errors

A bad input dies with an object of `Math::RiceMath::Uncertain::Error` or of a subclass. Each of them is of the class that `UncertainError()` names. The object has these parts:

- `->isa(UncertainError())` is true for each library error.
- `->kind` gives the name of the error.
- `->message` gives the text. The object also gives this text when you print it.

The kinds are:

| Kind | Cause |
| --- | --- |
| `InvalidStdDev` | A standard deviation is below 0 or is NaN. |
| `DimensionMismatch` | The covariance table does not fit the list of nominal values. |
| `NonFiniteCovariance` | An entry of the covariance table is NaN or infinite. |
| `NotSymmetric` | The covariance table is not symmetric. |
| `NotPositiveSemidefinite` | A direction of the covariance table has a negative spread. |
| `VarIdExhausted` | The library has no new input identity left. |

Catch an error with `eval`, as in the second quick start program. The `UncertainN` constructors give `undef` and do not die.

## Number types

- Numbers are Perl native floating point numbers. They are double precision (64 bit). The module has no single precision type.
- `Uncertain` holds any number of inputs. `UncertainN` holds a fixed count n of inputs. You give n when you make a value.
- `VarId` is an input identity. `VarId->new` gives an unsigned integer in `value`. The Monte Carlo seed is an unsigned 64-bit integer. Perl needs 64-bit integers for it.
- An out-of-domain input gives NaN (not a number) or infinity, as in the other languages.

## Accuracy

The Rust core was compared with two references. The references are the Python package `uncertainties` 3.2.4 and mpmath 1.3.0 derivatives at 50 decimal digits. For arithmetic, the largest relative errors are `2.12e-15` and `3.16e-15`, in that order. For math functions, they are `9.53e-11` and `9.42e-14`. These are results for test cases. They are not bounds for each input.

The Perl tests replay the same test cases through this module. Arithmetic uses the same order of operations as the Rust core. The math functions use the C library of your Perl, so a result can differ from Rust in the last bits. The Monte Carlo summary can also differ.

## Release notes

Newest first. This list holds what a user of Perl can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md).

- Unreleased: the Perl module is in this repository only. It is in no registry.
- 0.1.1 (2026-12-08): the module version is 0.1.1, the same as the Rust crate.
- 0.1.0 (2026-12-08): first release of the Rust crate. The Perl module follows its values, propagation, correlation, `UncertainN` and Monte Carlo check.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

These notes are for people who work on the module.

### Why this route

The dist is a pure-Perl port of the Rust crate. It has no run-time dependency outside the Perl core. The tests replay the generated test rows of the Rust core.

### Full example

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

### Build, lint and tests

To build the dist: `perl Makefile.PL`, `make distcheck`, `make dist` in a copy of `perl/`.

The gate (`tools/gate.sh`) runs these Perl steps:

- `perl -c` on every `.pm`, `.t`, `.pl` file and `Makefile.PL`, and `podchecker` on every `.pm`.
- `perlcritic` at severity 3 with `perl/.perlcriticrc`.
- `perltidy` with `perl/.perltidyrc`: the output must show no change.
- `prove -I perl/lib -r perl/t`.

The test `perl/t/20-docs.t` runs each Perl example of this page and compares the printed result with the text block after it. Write a lint exception only in this form:

```sh
## no critic (Policy::Name) -- reason
```
