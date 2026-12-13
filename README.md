# ricemath-uncertain

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres. You then know how much paint or floor board to buy.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. The library works in Rust, and you can use it from other languages.

This crate has these main points:

- It uses GUM first-order propagation. It tracks the correlation of the inputs.
- It has a Monte Carlo check (JCGM 101) for normally distributed inputs.
- It supports `no_std` when you turn off the default feature `std`.
- `UncertainN` uses no allocation. `Uncertain` needs an allocator.
- The default build has no unsafe code.
- All transcendental math (logarithms, powers, trigonometry) goes through `libm`. Results have the same bits on every platform.

## Install

Run this command in your project:

```sh
cargo add ricemath-uncertain
```

Or add this line under `[dependencies]` in `Cargo.toml`:

```toml
ricemath-uncertain = "0.1"
```

- Versions: Rust 1.85 or newer (edition 2024). The newest release on crates.io is 0.1.1.
- Platforms: all targets that Rust supports. The default code is the same on every platform.
- Faster batch code: x86-64 (AVX2) and aarch64 (NEON), with the optional feature `simd`. See [Number types](#number-types).
- `no_std`: set `default-features = false`.

Import the types and functions that you need:

```rust,ignore
use ricemath_uncertain::{Uncertain, covariance};
```

For another language, use the Languages line at the top of this page.

## Quick start

Each value has a best guess and a standard deviation (the usual size of the error).
Lengths and their standard deviations are in metres.
The area and its standard deviation are in square metres.
The program shows that `length - clone` has no uncertainty, because a clone keeps the identity of its input.

### Get a result

```rust,ignore
use ricemath_uncertain::{Uncertain, UncertainError};

fn main() -> Result<(), UncertainError> {
    let length = Uncertain::new(10.0, 0.5)?; // metres
    let width = Uncertain::new(3.0, 0.2)?; // metres
    let area = &length * &width; // square metres
    println!("area = {} +/- {}", area.nominal(), area.std_dev());
    let same = length.clone();
    let repeated = &length - &same;
    println!("length - clone = {} +/- {}", repeated.nominal(), repeated.std_dev());
    Ok(())
}
```

```text
area = 30 +/- 2.5
length - length = 0 +/- 0
```

### Show an error

`Uncertain::new` gives an error when the standard deviation is negative.

```rust,ignore
use ricemath_uncertain::{Uncertain, UncertainError};

fn main() {
    match Uncertain::new(3.0, -0.5) {
        Ok(_) => println!("made a value"),
        Err(UncertainError::InvalidStdDev) => println!("the standard deviation must be zero or more"),
        Err(other) => println!("other error: {other:?}"),
    }
}
```

```text
the standard deviation must be zero or more
```

## Functions

Use the table to find a function. Each name links to its section.
The crate has no unit types. Use consistent units.
`U` is the unit of an input. A returned uncertainty has the same unit as its best guess.
`Uncertain` uses `f64`. `UncertainN` works with `f32` and `f64`, so each `UncertainN` section covers both types.
Math methods of `UncertainN` have the same names as the `Uncertain` methods below.
Each example prints its result with `println!`. The text block after it shows the printed result.

| Function | What it does | Needs |
|---|---|---|
| [`Uncertain::new`](#uncertainnew) | Makes a measured value from your best guess and its uncertainty. | feature `alloc` |
| [`Uncertain::exact`](#uncertainexact) | Makes a constant that has no uncertainty. | feature `alloc` |
| [`Uncertain::nominal`](#uncertainnominal) | Tells you the best guess of a value. | feature `alloc` |
| [`Uncertain::std_dev`](#uncertainstd_dev) | Tells you how uncertain a value is. | feature `alloc` |
| [`Uncertain::variance`](#uncertainvariance) | Tells you the spread of a value as a squared number. | feature `alloc` |
| [`Uncertain::derivatives`](#uncertainderivatives) | Tells you which inputs a value depends on, and how strongly. | feature `alloc` |
| [`Uncertain::powi`](#uncertainpowi) | Raises a value to a whole-number power. | feature `alloc` |
| [`Uncertain::powf`](#uncertainpowf) | Raises a value to a fixed real power. | feature `alloc` |
| [`Uncertain::pow`](#uncertainpow) | Raises one uncertain value to the power of another uncertain value. | feature `alloc` |
| [`Uncertain::log`](#uncertainlog) | Takes the logarithm of a value to a base that you choose. | feature `alloc` |
| [`Uncertain::atan2`](#uncertainatan2) | Finds the angle of a point from its two coordinates. | feature `alloc` |
| [`Uncertain::hypot`](#uncertainhypot) | Finds the length of the long side of a right triangle from the two short sides. | feature `alloc` |
| [`Uncertain::abs`](#uncertainabs) | Gives the size of a value and drops its sign. | feature `alloc` |
| [`Uncertain::exp`](#uncertainexp) | Finds e raised to the value. | feature `alloc` |
| [`Uncertain::exp2`](#uncertainexp2) | Finds 2 raised to the value. | feature `alloc` |
| [`Uncertain::exp_m1`](#uncertainexp_m1) | Finds e raised to the value, minus 1, exact for small values. | feature `alloc` |
| [`Uncertain::ln`](#uncertainln) | Finds the natural logarithm of the value. | feature `alloc` |
| [`Uncertain::ln_1p`](#uncertainln_1p) | Finds the natural logarithm of 1 plus the value, exact for small values. | feature `alloc` |
| [`Uncertain::log10`](#uncertainlog10) | Finds the logarithm to base 10 of the value. | feature `alloc` |
| [`Uncertain::log2`](#uncertainlog2) | Finds the logarithm to base 2 of the value. | feature `alloc` |
| [`Uncertain::sqrt`](#uncertainsqrt) | Finds the square root of the value. | feature `alloc` |
| [`Uncertain::cbrt`](#uncertaincbrt) | Finds the cube root of the value. | feature `alloc` |
| [`Uncertain::sin`](#uncertainsin) | Finds the sine of an angle. | feature `alloc` |
| [`Uncertain::cos`](#uncertaincos) | Finds the cosine of an angle. | feature `alloc` |
| [`Uncertain::tan`](#uncertaintan) | Finds the tangent of an angle. | feature `alloc` |
| [`Uncertain::asin`](#uncertainasin) | Finds the angle whose sine is the value. | feature `alloc` |
| [`Uncertain::acos`](#uncertainacos) | Finds the angle whose cosine is the value. | feature `alloc` |
| [`Uncertain::atan`](#uncertainatan) | Finds the angle whose tangent is the value. | feature `alloc` |
| [`Uncertain::sinh`](#uncertainsinh) | Finds the hyperbolic sine of the value. | feature `alloc` |
| [`Uncertain::cosh`](#uncertaincosh) | Finds the hyperbolic cosine of the value. | feature `alloc` |
| [`Uncertain::tanh`](#uncertaintanh) | Finds the hyperbolic tangent of the value. | feature `alloc` |
| [`Uncertain::asinh`](#uncertainasinh) | Finds the inverse hyperbolic sine of the value. | feature `alloc` |
| [`Uncertain::acosh`](#uncertainacosh) | Finds the inverse hyperbolic cosine of the value. | feature `alloc` |
| [`Uncertain::atanh`](#uncertainatanh) | Finds the inverse hyperbolic tangent of the value. | feature `alloc` |
| [`erf`](#erf) | Finds the error function, which gives the chance that a normal measurement falls within a range. | feature `alloc` |
| [`erfc`](#erfc) | Finds the complementary error function, which is one minus the error function. | feature `alloc` |
| [`gamma`](#gamma) | Finds the gamma function, which extends the factorial to real numbers. | feature `alloc` |
| [`covariance`](#covariance) | Tells you how much two results move together. | feature `alloc` |
| [`correlation`](#correlation) | Tells you how strongly two results move together, as a number from -1 to 1. | feature `alloc` |
| [`covariance_matrix`](#covariance_matrix) | Gives a table of how every pair in a list of results moves together. | feature `alloc` |
| [`correlated_values`](#correlated_values) | Makes a set of measured values that you know move together. | feature `alloc` |
| [`Uncertain::propagate_numeric`](#uncertainpropagate_numeric) | Carries uncertainty through any formula that you write as a Rust function. | feature `alloc` |
| [`UncertainN::input`](#uncertainninput) | Makes a measured value for a fixed-size calculation. | nothing extra |
| [`UncertainN::exact`](#uncertainnexact) | Makes a constant for a fixed-size calculation. | nothing extra |
| [`UncertainN::correlated`](#uncertainncorrelated) | Makes a set of fixed-size values that move together, from a covariance table. | nothing extra |
| [`UncertainN::propagate`](#uncertainnpropagate) | Carries uncertainty through a formula that you write with dual numbers (numbers that carry their slope). | nothing extra |
| [`UncertainN::propagate_many`](#uncertainnpropagate_many) | Like `propagate`, but the formula gives several results. | nothing extra |
| [`add_batch`](#add_batch) | Adds two lists of values, item by item. | nothing extra |
| [`sub_batch`](#sub_batch) | Subtracts two lists of values, item by item. | nothing extra |
| [`mul_batch`](#mul_batch) | Multiplies two lists of values, item by item. | nothing extra |
| [`div_batch`](#div_batch) | Divides two lists of values, item by item. | nothing extra |
| [`covariance_batch`](#covariance_batch) | Finds how pairs of items move together, item by item. | nothing extra |
| [`variance_batch`](#variance_batch) | Finds the spread of each item in a list. | nothing extra |
| [`batch_kernel`](#batch_kernel) | Tells you which fast code the batch functions use on this machine. | nothing extra |
| [`monte_carlo`](#monte_carlo) | Tries many random inputs through your formula. | feature `mc` |
| [`McResult::agrees_with`](#mcresultagrees_with) | Tells you if the quick method and the Monte Carlo method give the same spread. | feature `mc` |

- [Propagate measurement uncertainty through arithmetic](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/guide/propagate-measurement-uncertainty.md). Results from shared inputs stay correlated.
- [Compute covariance and construct correlated inputs](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/guide/compute-covariance-and-correlated-inputs.md) with Cholesky factorization.
- [Propagate uncertainty through math functions](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/guide/propagate-uncertainty-through-math-functions.md): logarithms, powers, trigonometry, error functions and gamma.
- [Check linear propagation with Monte Carlo](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/guide/check-uncertainty-with-monte-carlo.md) for normally distributed inputs.
- [Propagate uncertainty without an allocator](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/guide/propagate-uncertainty-without-alloc.md) with fixed-size `f32` or `f64` values and batch arithmetic.
- [Propagate uncertainty over slices](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/guide/propagate-uncertainty-over-slices-with-batch-functions.md) with `add_batch`, `mul_batch` and `variance_batch`.

The [guide index](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/guide/index.md) has a "Which function do I need?" map.
The [derivative domains](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/derivatives.md) give the rules for each method.

You can use `+`, `-`, `*`, `/` and negation with uncertain values and with plain numbers.
A clone of an `Uncertain` keeps its input identities.
Each call to `Uncertain::new` creates an independent input.
`Uncertain` and `UncertainN` have these math methods: `exp`, `exp2`, `exp_m1`, `ln`, `ln_1p`, `log10`, `log2`, `log`, `sqrt`, `cbrt`, `powi`, `powf`, `pow`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, `abs` and `hypot`.
`UncertainN` has `erf`, `erfc` and `gamma` as methods. For `Uncertain`, use the free functions.

- Trigonometric inputs and inverse trigonometric outputs use radians.
- Logarithms, exponentials, hyperbolic functions and special functions use dimensionless arguments.
- Powers and roots change the units.
- `abs` and `hypot` keep the units.
- `atan2` takes two inputs with the same units.

The model can be nonlinear across the input distributions.
In that case, use `monte_carlo` to check the linear approximation.

**Making and reading uncertain numbers**

### `Uncertain::new`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

- **Call:**

```rust
pub fn new(nominal: f64, std_dev: f64) -> Result<Uncertain, UncertainError>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominal` | `f64` | any unit U | the best guess, in any unit. Any `f64` number. | none |
| `std_dev` | `f64` | same unit U | the uncertainty (standard deviation), in the same unit. | It must be zero or more, and not NaN. |

- **Result:** type `Result<Uncertain, UncertainError>`. A new uncertain number that is independent of all others.

  `Uncertain` holds a best guess and the slopes to each input. It has no public fields. Read it with `nominal`, `std_dev`, `variance` and `derivatives`. A clone keeps its input identities.

  `UncertainError` is an enum with these variants: `InvalidStdDev`, `VarIdExhausted`, `DimensionMismatch`, `NonFiniteCovariance`, `NotSymmetric` and `NotPositiveSemidefinite`. The [Errors](#errors) section explains each one.

- **Errors:** `std_dev` is negative or NaN (error `InvalidStdDev`). It also fails if all input identities are used (`VarIdExhausted`).

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let length = Uncertain::new(10.0, 0.5).unwrap();
println!("{} +/- {}", length.nominal(), length.std_dev());
let bad = Uncertain::new(10.0, -0.5);
println!("{:?}", bad.err());
```

```text
10 +/- 0.5
Some(InvalidStdDev)
```

- **Method:** It stores the value, and gives the value a new identity with derivative 1.

### `Uncertain::exact`

**In plain words:** Makes a constant that has no uncertainty. Use it for a number that you know exactly, such as a conversion factor.

- **Call:**

```rust
pub fn exact(value: f64) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `f64` | any unit U | the number, in any unit. | Any `f64`, also infinity and NaN. |

- **Result:** type `Uncertain`. An uncertain number with uncertainty zero.

- **Errors:** None. This function gives no error.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let factor = Uncertain::exact(2.54);
println!("{} +/- {}", factor.nominal(), factor.std_dev());
```

```text
2.54 +/- 0
```

- **Method:** It stores the value with no input identity.

### `Uncertain::nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

- **Call:**

```rust
pub fn nominal(&self) -> f64
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | any unit U | The value that you call it on. | none |

- **Result:** type `f64`. The best guess, in the unit of the value.

- **Errors:** None. This function gives no error.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let length = Uncertain::new(10.0, 0.5).unwrap();
println!("{}", length.nominal());
```

```text
10
```

- **Method:** It returns the stored value.

### `Uncertain::std_dev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

- **Call:**

```rust
pub fn std_dev(&self) -> f64
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | any unit U | The value that you call it on. | none |

- **Result:** type `f64`. The standard deviation, in the unit of the value. It is zero or more, or NaN if an input was NaN.

- **Errors:** None. This function gives no error.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let length = Uncertain::new(10.0, 0.5).unwrap();
println!("{}", length.std_dev());
```

```text
0.5
```

- **Method:** It combines the stored derivatives with the input uncertainties, as a square root of a sum of squares.

### `Uncertain::variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

- **Call:**

```rust
pub fn variance(&self) -> f64
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | any unit U | The value that you call it on. | none |

- **Result:** type `f64`. The variance, in the square of the unit of the value.

- **Errors:** None. This function gives no error.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let length = Uncertain::new(10.0, 0.5).unwrap();
println!("{}", length.variance());
```

```text
0.25
```

- **Method:** It is the covariance of the value with itself.

### `Uncertain::derivatives`

**In plain words:** Tells you which inputs a value depends on, and how strongly. Use it to find which input adds most to the uncertainty.

- **Call:**

```rust
pub fn derivatives(&self) -> impl ExactSizeIterator<Item = (VarId, f64)> + '_
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | any unit U | The value that you call it on. | none |

- **Result:** type `impl ExactSizeIterator<Item = (VarId, f64)> + '_`. A list of pairs. Each pair has an input identity (`VarId`) and the slope of the value for that input.

  `VarId` is the identity of one independent input. It has no public fields. It can be copied, compared, sorted and hashed.

- **Errors:** None. This function gives no error.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let length = Uncertain::new(10.0, 0.5).unwrap();
let width = Uncertain::new(3.0, 0.2).unwrap();
let area = &length * &width;
for (_id, slope) in area.derivatives() {
    println!("slope {slope}");
}
```

```text
slope 3
slope 10
```

- **Method:** It returns the stored first-order derivatives.

**Combining values in a calculation**

### `Uncertain::powi`

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

- **Call:**

```rust
pub fn powi(&self, argument: i32) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | any unit U | The value that you call it on. | none |
| `argument` | `i32` | none | the exponent, a whole number (`i32`). | none |

- **Result:** type `Uncertain`. An uncertain number.

- **Errors:** The value is zero and the exponent is negative, or the result is out of range. The result is then infinite or NaN. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(3.0, 0.1).unwrap();
let y = x.powi(2);
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
9 +/- 0.6000000000000001
```

- **Method:** It multiplies the uncertainty by n times the value to the power n-1.

### `Uncertain::powf`

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

- **Call:**

```rust
pub fn powf(&self, argument: f64) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | any unit U | The value that you call it on. | none |
| `argument` | `f64` | none | the exponent, any `f64`, with no uncertainty. | none |

- **Result:** type `Uncertain`. An uncertain number.

- **Errors:** The value is negative and the exponent is not a whole number, or the value is zero and the exponent is negative. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(4.0, 0.1).unwrap();
let y = x.powf(0.5);
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
2 +/- 0.025
```

- **Method:** It uses the derivative n times x to the power n-1.

### `Uncertain::pow`

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

- **Call:**

```rust
pub fn pow(&self, rhs: &Uncertain) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | any unit U | The value that you call it on. | none |
| `rhs` | `&Uncertain` | see meaning | the exponent, an uncertain number. | none |

- **Result:** type `Uncertain`. An uncertain number.

- **Errors:** The power is undefined, for example a negative base with a fraction as exponent. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(3.0, 0.1).unwrap();
let e = Uncertain::new(2.0, 0.05).unwrap();
let y = x.pow(&e);
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
9 +/- 0.7774362768513879
```

- **Method:** It adds the derivative for the base and the derivative for the exponent.

### `Uncertain::log`

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

- **Call:**

```rust
pub fn log(&self, argument: f64) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | any unit U | The value that you call it on. | none |
| `argument` | `f64` | none | the base, a positive `f64` that is not 1. | the base, a positive `f64` that is not 1. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is zero or negative, or the base is not valid. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(100.0, 1.0).unwrap();
let y = x.log(10.0);
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
2 +/- 0.004342944819032518
```

- **Method:** It divides the natural logarithm of the value by the natural logarithm of the base.

### `Uncertain::atan2`

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

- **Call:**

```rust
pub fn atan2(&self, rhs: &Uncertain) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | any unit U | The value that you call it on. | none |
| `rhs` | `&Uncertain` | see meaning | the x coordinate, in the same unit. | none |

- **Result:** type `Uncertain`. The angle in radians, from -pi to pi.

- **Errors:** Both coordinates are zero. The slope is then NaN. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let north = Uncertain::new(1.0, 0.05).unwrap();
let east = Uncertain::new(2.0, 0.05).unwrap();
let y = north.atan2(&east);
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.4636476090008061 +/- 0.022360679774997897
```

- **Method:** It uses the partial derivatives of the two-argument arc tangent.

### `Uncertain::hypot`

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

- **Call:**

```rust
pub fn hypot(&self, rhs: &Uncertain) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | any unit U | The value that you call it on. | none |
| `rhs` | `&Uncertain` | see meaning | the other side, in the same unit. | none |

- **Result:** type `Uncertain`. The length, in the same unit.

- **Errors:** Both sides are zero. The slope is then NaN. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let a = Uncertain::new(3.0, 0.1).unwrap();
let b = Uncertain::new(4.0, 0.1).unwrap();
let y = a.hypot(&b);
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
5 +/- 0.1
```

- **Method:** It uses the partial derivatives of the square root of the sum of squares.

### `Uncertain::abs`

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

- **Call:**

```rust
pub fn abs(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | any unit U | The value that you call it on. | none |

- **Result:** type `Uncertain`. Unit: U. An uncertain number that is zero or more.

- **Errors:** The value is exactly zero. The slope there is not defined, so the result can be NaN. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(-2.0, 0.1).unwrap();
let y = x.abs();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
2 +/- 0.1
```

- **Method:** It copies the value and changes the sign of the derivatives if the value is negative.

**Math functions of one value**

### `Uncertain::exp`

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn exp(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be any real number. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.exp();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
1.6487212707001282 +/- 0.01648721270700128
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::exp2`

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn exp2(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be any real number. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.exp2();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
1.4142135623730951 +/- 0.009802581434685473
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::exp_m1`

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn exp_m1(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be any real number. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.exp_m1();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.6487212707001282 +/- 0.01648721270700128
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::ln`

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn ln(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be greater than zero. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.ln();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
-0.6931471805599453 +/- 0.02
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::ln_1p`

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn ln_1p(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be greater than -1. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not greater than -1. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.ln_1p();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.4054651081081644 +/- 0.006666666666666666
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::log10`

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn log10(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be greater than zero. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.log10();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
-0.3010299956639812 +/- 0.008685889638065035
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::log2`

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn log2(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be greater than zero. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.log2();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
-1 +/- 0.02885390081777927
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::sqrt`

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn sqrt(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | any unit U | The value that you call it on. | The value must be zero or more. |

- **Result:** type `Uncertain`. Unit: U^(1/2). An uncertain number.

- **Errors:** The value is not zero or more. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(4.0, 0.1).unwrap();
let y = x.sqrt();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
2 +/- 0.025
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::cbrt`

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn cbrt(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | any unit U | The value that you call it on. | The value must be any real number. |

- **Result:** type `Uncertain`. Unit: U^(1/3). An uncertain number.

- **Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(8.0, 0.1).unwrap();
let y = x.cbrt();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
2 +/- 0.008333333333333333
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::sin`

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn sin(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | radians | The value that you call it on. | The value must be any angle in radians. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not any angle in radians. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.sin();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.479425538604203 +/- 0.008775825618903728
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::cos`

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn cos(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | radians | The value that you call it on. | The value must be any angle in radians. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not any angle in radians. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.cos();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.8775825618903728 +/- 0.00479425538604203
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::tan`

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn tan(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | radians | The value that you call it on. | The value must be any angle in radians, but not near an odd multiple of pi/2. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not any angle in radians, but not near an odd multiple of pi/2. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.tan();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.5463024898437905 +/- 0.012984464104095246
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::asin`

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn asin(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be -1 to 1. |

- **Result:** type `Uncertain`. Unit: radians. An uncertain number.

- **Errors:** The value is not -1 to 1. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.asin();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.5235987755982989 +/- 0.011547005383792518
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::acos`

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn acos(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be -1 to 1. |

- **Result:** type `Uncertain`. Unit: radians. An uncertain number.

- **Errors:** The value is not -1 to 1. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.acos();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
1.0471975511965979 +/- 0.011547005383792518
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::atan`

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn atan(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be any real number. |

- **Result:** type `Uncertain`. Unit: radians. An uncertain number.

- **Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.atan();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.4636476090008061 +/- 0.008
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::sinh`

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn sinh(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be any real number. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.sinh();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.5210953054937474 +/- 0.011276259652063808
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::cosh`

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn cosh(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be any real number. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.cosh();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
1.1276259652063807 +/- 0.005210953054937474
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::tanh`

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn tanh(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be any real number. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.tanh();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.46211715726000974 +/- 0.007864477329659275
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::asinh`

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn asinh(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be any real number. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.asinh();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.48121182505960347 +/- 0.00894427190999916
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::acosh`

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn acosh(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be 1 or more. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not 1 or more. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(2.0, 0.01).unwrap();
let y = x.acosh();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
1.3169578969248166 +/- 0.005773502691896259
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::atanh`

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn atanh(&self) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Uncertain` | none (dimensionless) | The value that you call it on. | The value must be greater than -1 and less than 1. |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not greater than -1 and less than 1. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = x.atanh();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.5493061443340548 +/- 0.013333333333333332
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Special functions**

### `erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn erf(value: &Uncertain) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `&Uncertain` | any unit U | an uncertain number, any real number. It has no unit. | none |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::{Uncertain, erf};
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = erf(&x);
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.5204998778130465 +/- 0.008787825789354447
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn erfc(value: &Uncertain) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `&Uncertain` | any unit U | an uncertain number, any real number. It has no unit. | none |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::{Uncertain, erfc};
let x = Uncertain::new(0.5, 0.01).unwrap();
let y = erfc(&x);
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
0.4795001221869535 +/- 0.008787825789354447
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

- **Call:**

```rust
pub fn gamma(value: &Uncertain) -> Uncertain
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `&Uncertain` | any unit U | an uncertain number, not zero and not a negative whole number. It has no unit. | none |

- **Result:** type `Uncertain`. Unit: none (dimensionless). An uncertain number.

- **Errors:** The value is not not zero and not a negative whole number. The result is then NaN or infinite. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::{Uncertain, gamma};
let x = Uncertain::new(3.0, 0.1).unwrap();
let y = gamma(&x);
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
2 +/- 0.18455686701969345
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Shared inputs and covariance**

### `covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

- **Call:**

```rust
pub fn covariance(a: &Uncertain, b: &Uncertain) -> f64
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&Uncertain` | see meaning | an uncertain number. | none |
| `b` | `&Uncertain` | see meaning | an uncertain number. | none |

- **Result:** type `f64`. The covariance, in the unit of `a` times the unit of `b`.

- **Errors:** None. This function gives no error. A NaN input gives NaN.

- **Example:**

```rust,ignore
use ricemath_uncertain::{Uncertain, covariance};
let length = Uncertain::new(10.0, 0.5).unwrap();
let width = Uncertain::new(3.0, 0.2).unwrap();
let sum = &length + &width;
println!("{}", covariance(&length, &sum));
```

```text
0.25
```

- **Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### `correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

- **Call:**

```rust
pub fn correlation(a: &Uncertain, b: &Uncertain) -> f64
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&Uncertain` | see meaning | an uncertain number. | none |
| `b` | `&Uncertain` | see meaning | an uncertain number. | none |

- **Result:** type `f64`. The correlation coefficient. It has no unit.

- **Errors:** None. This function gives no error. A value with zero uncertainty gives NaN.

- **Example:**

```rust,ignore
use ricemath_uncertain::{Uncertain, correlation};
let length = Uncertain::new(10.0, 0.5).unwrap();
let width = Uncertain::new(3.0, 0.2).unwrap();
let sum = &length + &width;
println!("{}", correlation(&length, &sum));
```

```text
0.9284766908852592
```

- **Method:** It divides the covariance by the product of the two standard deviations.

### `covariance_matrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

- **Call:**

```rust
pub fn covariance_matrix(values: &[Uncertain]) -> Vec<Vec<f64>>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `&[Uncertain]` | see meaning | a slice of uncertain numbers. It can be empty. | none |

- **Result:** type `Vec<Vec<f64>>`. A square table (list of lists) with one row for each value.

- **Errors:** None. This function gives no error.

- **Example:**

```rust,ignore
use ricemath_uncertain::{Uncertain, covariance_matrix};
let length = Uncertain::new(10.0, 0.5).unwrap();
let width = Uncertain::new(3.0, 0.2).unwrap();
let sum = &length + &width;
let matrix = covariance_matrix(&[length, sum]);
println!("{matrix:?}");
```

```text
[[0.25, 0.25], [0.25, 0.29000000000000004]]
```

- **Method:** It finds the covariance of each pair.

### `correlated_values`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

- **Call:**

```rust
pub fn correlated_values(nominals: &[f64], cov: &[Vec<f64>]) -> Result<Vec<Uncertain>, UncertainError>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominals` | `&[f64]` | see meaning | the best guesses, any `f64`. | none |
| `cov` | `&[Vec<f64>]` | see meaning | a square table of covariances. | It must be as wide as `nominals`, symmetric and positive semidefinite. |

- **Result:** type `Result<Vec<Uncertain>, UncertainError>`. A list of uncertain numbers, one for each nominal.

- **Errors:** The table has the wrong size (`DimensionMismatch`), has an entry that is not finite (`NonFiniteCovariance`), is not symmetric (`NotSymmetric`) or is not positive semidefinite (`NotPositiveSemidefinite`).

- **Example:**

```rust,ignore
use ricemath_uncertain::{correlated_values, covariance};
let inputs = correlated_values(&[3.0, 2.0], &[vec![1.0, 0.5], vec![0.5, 1.0]]).unwrap();
println!("{}", covariance(&inputs[0], &inputs[1]));
let bad = correlated_values(&[3.0], &[]);
println!("{:?}", bad.err());
```

```text
0.5
Some(DimensionMismatch)
```

- **Method:** It splits the table with a Cholesky factorisation and builds each value from shared base inputs.

**Numeric propagation**

### `Uncertain::propagate_numeric`

**In plain words:** Carries uncertainty through any formula that you write as a Rust function. Use it when no ready function fits the formula.

- **Call:**

```rust
pub fn propagate_numeric<const K: usize, E, F>(inputs: [&Uncertain;K], steps: Option<[f64;K]>, f: F) -> Result<Uncertain, NumericError<E>>
where F: FnMut([f64;K]) -> Result<f64, E>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `inputs` | `[&Uncertain; K]` | see meaning | the uncertain inputs, as an array of references. | none |
| `steps` | `Option<[f64; K]>` | see meaning | a small step for each input, or `None` to choose one. | An input that is zero and uncertain needs its own step. A step must be more than zero and finite. |
| `f` | `F` | see meaning | your function. It takes the numbers and gives a number or your own error. | none |

- **Result:** type `Result<f64, E>`. An uncertain number.

  `NumericError<E>` is an enum with these variants: `StepRequired { index }` (an uncertain input is zero and has no step), `InvalidStep { index }` (a step is not valid), `NonFiniteResult { index, upper }` (your function gave a value that is not finite; `index` is the input, or `None` for the centre call; `upper` is `true` for the `x + h` call) and `Function(E)` (your own error, unchanged).

- **Errors:** An input is zero and uncertain, and has no step (`StepRequired`). A step is not valid (`InvalidStep`). Your function gives a value that is not finite (`NonFiniteResult`). Your own error is passed on unchanged.

- **Example:**

```rust,ignore
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(2.0, 0.1).unwrap();
let y = Uncertain::propagate_numeric([&x], None, |[a]| Ok::<_, ()>(a * a)).unwrap();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
4 +/- 0.3999999999981666
```

- **Method:** It calls your function at two points near each input, and estimates the slope by the central difference.

**Fixed-size values**

### `UncertainN::input`

**In plain words:** Makes a measured value for a fixed-size calculation. Use it for each input that you measured.

- **Call:**

```rust
pub fn input(index: usize, nominal: T, std_dev: T) -> Option<UncertainN<T, N>>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index` | `usize` | none | the place of the input. | It must be less than N. |
| `nominal` | `T` | any unit U | the best guess, any number. | none |
| `std_dev` | `T` | same unit U | the uncertainty, zero or more, not NaN. | the uncertainty, zero or more, not NaN. |

- **Result:** type `Option<UncertainN<T, N>>`. `Some` value, or `None`.

  `UncertainN<T, N>` holds a best guess and `N` slopes in a fixed-size array. `T` is `f32` or `f64`. It has no allocation. It has the methods `nominal`, `std_dev`, `variance`, `derivatives`, `covariance` and `correlation`, the same operators as `Uncertain`, and the math methods of `Uncertain` that appear in this page.

- **Errors:** `index` is N or more, or `std_dev` is negative or NaN. The result is `None`.

- **Example:**

```rust,ignore
use ricemath_uncertain::UncertainN;
let length = UncertainN::<f64, 2>::input(0, 10.0, 0.5).unwrap();
println!("{} +/- {}", length.nominal(), length.std_dev());
println!("{}", UncertainN::<f64, 2>::input(2, 10.0, 0.5).is_none());
```

```text
10 +/- 0.5
true
```

- **Method:** It stores the value with derivative 1 in slot `index`.

### `UncertainN::exact`

**In plain words:** Makes a constant for a fixed-size calculation.

- **Call:**

```rust
pub fn exact(value: T) -> UncertainN<T, N>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `T` | any unit U | any number. | none |

- **Result:** type `UncertainN<T, N>`. A value with uncertainty zero.

- **Errors:** None. This function gives no error.

- **Example:**

```rust,ignore
use ricemath_uncertain::UncertainN;
let factor = UncertainN::<f64, 2>::exact(2.54);
println!("{} +/- {}", factor.nominal(), factor.std_dev());
```

```text
2.54 +/- 0
```

- **Method:** It stores the value with all derivatives zero.

### `UncertainN::correlated`

**In plain words:** Makes a set of fixed-size values that move together, from a covariance table.

- **Call:**

```rust
pub fn correlated(nominals: [T;N], cov: [[T;N];N]) -> Option<[UncertainN<T, N>;N]>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominals` | `[T; N]` | see meaning | N best guesses. | none |
| `cov` | `[[T; N]; N]` | see meaning | an N by N table. | It must be finite, symmetric and positive semidefinite. |

- **Result:** type `Option<[UncertainN<T, N>; N]>`. `Some` array of N values, or `None`.

- **Errors:** An entry is not finite, the table is not symmetric, or it is not positive semidefinite. The result is `None`.

- **Example:**

```rust,ignore
use ricemath_uncertain::UncertainN;
let [a, b] = UncertainN::<f64, 2>::correlated([3.0, 2.0], [[1.0, 0.5], [0.5, 1.0]]).unwrap();
println!("{}", a.covariance(&b));
```

```text
0.5
```

- **Method:** It uses a Cholesky factorisation of the table.

### `UncertainN::propagate`

**In plain words:** Carries uncertainty through a formula that you write with dual numbers (numbers that carry their slope). Use it for a custom formula with exact slopes.

- **Call:**

```rust
pub fn propagate<const K: usize, E>(inputs: [&UncertainN<f64, N>;K], f: impl FnOnce([Dual<f64, K>;K]) -> Result<Dual<f64, K>, E>) -> Result<UncertainN<f64, N>, E>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `inputs` | `[&UncertainN<f64, N>; K]` | see meaning | K fixed-size values, as references. | none |
| `f` | `impl FnOnce([Dual<f64, K>; K]) -> Result<Dual<f64, K>` | see meaning | your function on dual numbers. It gives a dual number or your error. | none |
| `E>` | `` | see meaning |  | none |

- **Result:** type `Result<UncertainN<f64, N>, E>`. A fixed-size value, or your error.

- **Errors:** Your function returns an error. The error is passed on unchanged.

- **Example:**

```rust,ignore
use ricemath_uncertain::UncertainN;
let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1).unwrap();
let y = UncertainN::<f64, 1>::propagate([&x], |[a]| Ok::<_, ()>(a * a)).unwrap();
println!("{} +/- {}", y.nominal(), y.std_dev());
```

```text
4 +/- 0.4
```

- **Method:** It runs your function once, and combines the slopes with the input slopes.

### `UncertainN::propagate_many`

**In plain words:** Like `propagate`, but the formula gives several results. The results keep their shared inputs.

- **Call:**

```rust
pub fn propagate_many<const K: usize, const M: usize, E>(inputs: [&UncertainN<f64, N>;K], f: impl FnOnce([Dual<f64, K>;K]) -> Result<[Dual<f64, K>;M], E>) -> Result<[UncertainN<f64, N>;M], E>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `inputs` | `[&UncertainN<f64, N>; K]` | see meaning | K fixed-size values. | none |
| `f` | `impl FnOnce([Dual<f64, K>; K]) -> Result<[Dual<f64, K>; M]` | see meaning | your function. It gives M dual numbers or your error. | none |
| `E>` | `` | see meaning |  | none |

- **Result:** type `Result<[UncertainN<f64, N>; M], E>`. An array of M fixed-size values, or your error.

- **Errors:** Your function returns an error. No partial result is given.

- **Example:**

```rust,ignore
use ricemath_uncertain::UncertainN;
let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1).unwrap();
let [a, b] = UncertainN::<f64, 1>::propagate_many([&x], |[v]| Ok::<_, ()>([v, v * v])).unwrap();
println!("{}", a.covariance(&b));
```

```text
0.04000000000000001
```

- **Method:** It runs your function once, and combines the slopes for each output.

**Batch functions**

### `add_batch`

**In plain words:** Adds two lists of values, item by item. Use it for many calculations of the same kind.

- **Call:**

```rust
pub fn add_batch<T: Float, const N: usize>(a: &[UncertainN<T, N>], b: &[UncertainN<T, N>], out: &mut [UncertainN<T, N>]) -> Result<(), BatchError>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&[UncertainN<T, N>]` | see meaning | the first slice. | none |
| `b` | `&[UncertainN<T, N>]` | see meaning | the second slice. | none |
| `out` | `&mut [UncertainN<T, N>]` | see meaning | the slice for the results. | none |

- **Result:** type `Result<(), BatchError>`. The results are written to `out`. The function gives `Ok`.

  `BatchError` is an enum with one variant: `LengthMismatch { a, b, out }`. The fields are the lengths of the two inputs and of the output.

- **Errors:** The three slices have different lengths (`LengthMismatch`). Nothing is written then.

- **Example:**

```rust,ignore
use ricemath_uncertain::{UncertainN, add_batch};
let a = [UncertainN::<f64, 2>::input(0, 10.0, 0.5).unwrap(), UncertainN::<f64, 2>::input(0, 12.0, 0.5).unwrap()];
let b = [UncertainN::<f64, 2>::input(1, 3.0, 0.2).unwrap(), UncertainN::<f64, 2>::input(1, 4.0, 0.2).unwrap()];
let mut out = [UncertainN::<f64, 2>::exact(0.0); 2];
add_batch(&a, &b, &mut out).unwrap();
println!("{} +/- {}", out[1].nominal(), out[1].std_dev());
let mut short = [UncertainN::<f64, 2>::exact(0.0); 1];
println!("{:?}", add_batch(&a, &b, &mut short));
```

```text
16 +/- 0.5385164807134505
Err(LengthMismatch { a: 2, b: 2, out: 1 })
```

- **Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

### `sub_batch`

**In plain words:** Subtracts two lists of values, item by item. Use it for many calculations of the same kind.

- **Call:**

```rust
pub fn sub_batch<T: Float, const N: usize>(a: &[UncertainN<T, N>], b: &[UncertainN<T, N>], out: &mut [UncertainN<T, N>]) -> Result<(), BatchError>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&[UncertainN<T, N>]` | see meaning | the first slice. | none |
| `b` | `&[UncertainN<T, N>]` | see meaning | the second slice. | none |
| `out` | `&mut [UncertainN<T, N>]` | see meaning | the slice for the results. | none |

- **Result:** type `Result<(), BatchError>`. The results are written to `out`. The function gives `Ok`.

- **Errors:** The three slices have different lengths (`LengthMismatch`). Nothing is written then.

- **Example:**

```rust,ignore
use ricemath_uncertain::{UncertainN, sub_batch};
let a = [UncertainN::<f64, 2>::input(0, 10.0, 0.5).unwrap(), UncertainN::<f64, 2>::input(0, 12.0, 0.5).unwrap()];
let b = [UncertainN::<f64, 2>::input(1, 3.0, 0.2).unwrap(), UncertainN::<f64, 2>::input(1, 4.0, 0.2).unwrap()];
let mut out = [UncertainN::<f64, 2>::exact(0.0); 2];
sub_batch(&a, &b, &mut out).unwrap();
println!("{} +/- {}", out[1].nominal(), out[1].std_dev());
let mut short = [UncertainN::<f64, 2>::exact(0.0); 1];
println!("{:?}", sub_batch(&a, &b, &mut short));
```

```text
8 +/- 0.5385164807134505
Err(LengthMismatch { a: 2, b: 2, out: 1 })
```

- **Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

### `mul_batch`

**In plain words:** Multiplies two lists of values, item by item. Use it for many calculations of the same kind.

- **Call:**

```rust
pub fn mul_batch<T: Float, const N: usize>(a: &[UncertainN<T, N>], b: &[UncertainN<T, N>], out: &mut [UncertainN<T, N>]) -> Result<(), BatchError>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&[UncertainN<T, N>]` | see meaning | the first slice. | none |
| `b` | `&[UncertainN<T, N>]` | see meaning | the second slice. | none |
| `out` | `&mut [UncertainN<T, N>]` | see meaning | the slice for the results. | none |

- **Result:** type `Result<(), BatchError>`. The results are written to `out`. The function gives `Ok`.

- **Errors:** The three slices have different lengths (`LengthMismatch`). Nothing is written then.

- **Example:**

```rust,ignore
use ricemath_uncertain::{UncertainN, mul_batch};
let a = [UncertainN::<f64, 2>::input(0, 10.0, 0.5).unwrap(), UncertainN::<f64, 2>::input(0, 12.0, 0.5).unwrap()];
let b = [UncertainN::<f64, 2>::input(1, 3.0, 0.2).unwrap(), UncertainN::<f64, 2>::input(1, 4.0, 0.2).unwrap()];
let mut out = [UncertainN::<f64, 2>::exact(0.0); 2];
mul_batch(&a, &b, &mut out).unwrap();
println!("{} +/- {}", out[1].nominal(), out[1].std_dev());
let mut short = [UncertainN::<f64, 2>::exact(0.0); 1];
println!("{:?}", mul_batch(&a, &b, &mut short));
```

```text
48 +/- 3.124099870362662
Err(LengthMismatch { a: 2, b: 2, out: 1 })
```

- **Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

### `div_batch`

**In plain words:** Divides two lists of values, item by item. Use it for many calculations of the same kind.

- **Call:**

```rust
pub fn div_batch<T: Float, const N: usize>(a: &[UncertainN<T, N>], b: &[UncertainN<T, N>], out: &mut [UncertainN<T, N>]) -> Result<(), BatchError>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&[UncertainN<T, N>]` | see meaning | the first slice. | none |
| `b` | `&[UncertainN<T, N>]` | see meaning | the second slice. | none |
| `out` | `&mut [UncertainN<T, N>]` | see meaning | the slice for the results. | none |

- **Result:** type `Result<(), BatchError>`. The results are written to `out`. The function gives `Ok`.

- **Errors:** The three slices have different lengths (`LengthMismatch`). Nothing is written then.

- **Example:**

```rust,ignore
use ricemath_uncertain::{UncertainN, div_batch};
let a = [UncertainN::<f64, 2>::input(0, 10.0, 0.5).unwrap(), UncertainN::<f64, 2>::input(0, 12.0, 0.5).unwrap()];
let b = [UncertainN::<f64, 2>::input(1, 3.0, 0.2).unwrap(), UncertainN::<f64, 2>::input(1, 4.0, 0.2).unwrap()];
let mut out = [UncertainN::<f64, 2>::exact(0.0); 2];
div_batch(&a, &b, &mut out).unwrap();
println!("{} +/- {}", out[1].nominal(), out[1].std_dev());
let mut short = [UncertainN::<f64, 2>::exact(0.0); 1];
println!("{:?}", div_batch(&a, &b, &mut short));
```

```text
3 +/- 0.19525624189766638
Err(LengthMismatch { a: 2, b: 2, out: 1 })
```

- **Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

### `covariance_batch`

**In plain words:** Finds how pairs of items move together, item by item.

- **Call:**

```rust
pub fn covariance_batch<T: Float, const N: usize>(a: &[UncertainN<T, N>], b: &[UncertainN<T, N>], out: &mut [T]) -> Result<(), BatchError>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `&[UncertainN<T, N>]` | see meaning | the first slice. | none |
| `b` | `&[UncertainN<T, N>]` | see meaning | the second slice. | none |
| `out` | `&mut [T]` | see meaning | the slice of numbers for the results. | none |

- **Result:** type `Result<(), BatchError>`. The covariances are written to `out`.

- **Errors:** The three slices have different lengths (`LengthMismatch`).

- **Example:**

```rust,ignore
use ricemath_uncertain::{UncertainN, covariance_batch};
let a = [UncertainN::<f64, 2>::input(0, 10.0, 0.5).unwrap(), UncertainN::<f64, 2>::input(0, 12.0, 0.5).unwrap()];
let b = [UncertainN::<f64, 2>::input(1, 3.0, 0.2).unwrap(), UncertainN::<f64, 2>::input(1, 4.0, 0.2).unwrap()];
let mut out = [0.0; 2];
covariance_batch(&a, &a, &mut out).unwrap();
println!("{out:?}");
let mut short = [0.0; 1];
println!("{:?}", covariance_batch(&a, &b, &mut short));
```

```text
[0.25, 0.25]
Err(LengthMismatch { a: 2, b: 2, out: 1 })
```

- **Method:** It computes the covariance of `a[k]` and `b[k]` for each k.

### `variance_batch`

**In plain words:** Finds the spread of each item in a list.

- **Call:**

```rust
pub fn variance_batch<T: Float, const N: usize>(values: &[UncertainN<T, N>], out: &mut [T]) -> Result<(), BatchError>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `&[UncertainN<T, N>]` | see meaning | the slice. | none |
| `out` | `&mut [T]` | see meaning | the slice of numbers for the results. | It must have the same length. |

- **Result:** type `Result<(), BatchError>`. The variances are written to `out`.

- **Errors:** The two slices have different lengths (`LengthMismatch`).

- **Example:**

```rust,ignore
use ricemath_uncertain::{UncertainN, variance_batch};
let b = [UncertainN::<f64, 2>::input(1, 3.0, 0.2).unwrap(), UncertainN::<f64, 2>::input(1, 4.0, 0.2).unwrap()];
let mut out = [0.0; 2];
variance_batch(&b, &mut out).unwrap();
println!("{out:?}");
let mut short = [0.0; 1];
println!("{:?}", variance_batch(&b, &mut short));
```

```text
[0.04000000000000001, 0.04000000000000001]
Err(LengthMismatch { a: 2, b: 2, out: 1 })
```

- **Method:** It is the covariance batch of the slice with itself.

### `batch_kernel`

**In plain words:** Tells you which fast code the batch functions use on this machine. Use it for reports and checks.

- **Call:**

```rust
pub fn batch_kernel() -> &'static str
```

- **Inputs:**

None. You call the function with no arguments.

- **Result:** type `&'static str`. A name: `x86-64-v3 avx2`, `aarch64 neon` or `scalar`.

- **Errors:** None. This function gives no error.

- **Example:**

```rust,ignore
use ricemath_uncertain::batch_kernel;
let name = batch_kernel();
println!("{}", ["scalar", "x86-64-v3 avx2", "aarch64 neon"].contains(&name));
```

```text
true
```

- **Method:** It reads the kernel that was chosen at build time.

**Monte Carlo check**

### `monte_carlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

- **Call:**

```rust
pub fn monte_carlo(inputs: &[Uncertain], f: impl Fn(&[f64]) -> f64, samples: usize, seed: u64) -> McResult
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `inputs` | `&[Uncertain]` | see meaning | the uncertain inputs, as a slice. It can be empty. | none |
| `f` | `impl Fn(&[f64]) -> f64, samples: usize, seed: u64` | see meaning | your function. It takes the numbers and gives one number. | none |

- **Result:** type `McResult`. A `McResult` with the number of samples, mean, standard deviation, and the 2.5 % and 97.5 % points.

  `McResult` has these public fields: `samples` (`usize`, the number of tries), `mean` (`f64`), `std_dev` (`f64`, with divisor `samples - 1`), `low` (`f64`, the 2.5 % point) and `high` (`f64`, the 97.5 % point). All values except `samples` have the unit of the result of your function.

- **Errors:** It gives NaN in all fields but `samples` when `samples` is 0, or when the covariance of the inputs cannot be factored. No error is returned.

- **Example:**

```rust,ignore
use ricemath_uncertain::{Uncertain, monte_carlo};
let length = Uncertain::new(2.0, 0.3).unwrap();
let result = monte_carlo(&[length], |v| v[0] * v[0], 200_000, 20_261_129);
println!("{} samples, mean {:.3}, std dev {:.3}", result.samples, result.mean, result.std_dev);
```

```text
200000 samples, mean 4.093, std dev 1.209
```

- **Method:** It draws from a normal distribution with the covariance of the inputs, and summarises the results of your function.

### `McResult::agrees_with`

**In plain words:** Tells you if the quick method and the Monte Carlo method give the same spread. Use it after `monte_carlo`.

- **Call:**

```rust
pub fn agrees_with(&self, linear: &Uncertain, rel_tol: f64) -> bool
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&McResult` | same unit as the result | The Monte Carlo result. | none |
| `linear` | `&Uncertain` | see meaning | the uncertain result from the quick method, in the same unit. | none |
| `rel_tol` | `f64` | none (a fraction) | the allowed difference as a fraction of the Monte Carlo spread. | Zero or more, not NaN. |

- **Result:** type `bool`. `true` or `false`.

- **Errors:** It returns `false` when a value is NaN or the tolerance is NaN.

- **Example:**

```rust,ignore
use ricemath_uncertain::{Uncertain, monte_carlo};
let length = Uncertain::new(2.0, 0.3).unwrap();
let linear = 3.0 * &length;
let result = monte_carlo(&[length], |v| 3.0 * v[0], 200_000, 20_261_129);
println!("{}", result.agrees_with(&linear, 0.02));
```

```text
true
```

- **Method:** It compares the two standard deviations, and the two means, within the tolerance.


## Errors

Most functions give no `Result`. Some functions return `None` or an error.

- `Uncertain::new` returns `UncertainError::InvalidStdDev` for a negative or NaN standard deviation. It accepts negative zero. It accepts positive infinity, but the propagated results can be nonfinite. Give a standard deviation of zero or more.
- `Uncertain::new` and `correlated_values` return `VarIdExhausted` when no input identity is left.
- `Uncertain::exact` creates a value with no uncertain inputs. It gives no error.

`correlated_values` returns these `UncertainError` variants:

| Error | Cause | What to correct |
|---|---|---|
| `DimensionMismatch` | The matrix size does not match the nominals, or a row has a different length. | Give an N by N matrix for N nominals. |
| `NonFiniteCovariance` | An entry of the matrix is not finite. | Use finite numbers only. |
| `NotSymmetric` | The matrix is not symmetric within the documented tolerance. | Make entry `i,j` equal to entry `j,i`. |
| `NotPositiveSemidefinite` | The Cholesky residuals fail the positive semidefinite check. | Use a valid covariance matrix. |

It accepts empty inputs and singular positive semidefinite matrices.
The [core specification](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/core-spec.md) gives the matrix-relative tolerance and residual rules.

- `UncertainN::input` returns `None` for an index outside `0..N`, or a negative or NaN deviation.
- `UncertainN::correlated` returns `None` for a nonfinite, asymmetric or non-positive-semidefinite covariance matrix.
- The [f32 specification](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/f32.md) gives the tolerance for each type.
- Batch functions return `BatchError::LengthMismatch` when slice lengths differ. They return it before they write output. Empty slices are valid.
- `Uncertain::propagate_numeric` returns `NumericError`. See its section.
- Math domain errors do not return `UncertainError`. The best guess follows `libm`. An undefined derivative gives a NaN uncertainty. For example, `sqrt` of an uncertain zero has an undefined derivative.
- `monte_carlo` returns NaN summary fields for zero samples. It does the same for an input covariance matrix that it cannot factor. Its standard deviation uses the sample divisor `samples - 1`, so one sample gives a NaN standard deviation.
- Monte Carlo supports normal input distributions only. Its output is a sample summary. It is not a general accuracy guarantee.

## Number types

`Uncertain` uses `f64` and needs an allocator. `UncertainN<T, N>` uses `f32` or `f64`, keeps at most `N` declared inputs and needs no allocator.
`UncertainN::input(index, nominal, std_dev)` declares a shared input by its index.
Keep each index and its deviation the same through a calculation.
The library depends on `libm` and `ricemath-core`.
The [f32 replay rule](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/f32.md) separates input rounding from arithmetic error. Do not apply the `f64` tolerances to `f32`.
A variance uses squared units. A derivative uses output units divided by input units.

| Feature selection | Available types and functions |
|---|---|
| Default `std` | Turns on `alloc`. `Uncertain` and the root functions that allocate use `f64`. |
| `default-features = false` | `no_std`, no allocator: `UncertainN<f32, N>`, `UncertainN<f64, N>` and batch functions. |
| No defaults, `features = ["alloc"]` | `no_std` with an allocator: also `Uncertain` and the root functions that allocate. |
| `features = ["mc"]` | Turns on `alloc`, `monte_carlo` and `McResult`. It also works without `std`. |
| `features = ["simd"]` | Fast batch kernels. See below. |

The batch functions `add_batch`, `sub_batch`, `mul_batch`, `div_batch`, `covariance_batch` and `variance_batch` work on slices of `UncertainN`.
They do not allocate, and they work without `std`.
Their results have the same bits as the scalar operators.

The default build uses scalar kernels and forbids unsafe code.
To turn on the SIMD kernels, run this command:

```sh
cargo add ricemath-uncertain --features simd
```

The `simd` feature compiles unsafe code only in `src/simd/`.
On x86-64, it selects the x86-64-v3 AVX2 kernel at run time. On aarch64, it uses NEON.
Other targets use the scalar kernel.
`no_std` without the necessary target feature also uses the scalar kernel.
The `libm` functions stay scalar.
To force the scalar kernel, set `RICEMATH_UNCERTAIN_BATCH_KERNEL=scalar`.
See the [measured benchmarks](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/benchmarks.md).

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation-report.json) records a comparison of `Uncertain` (`f64`) with two other methods:

- Method A: the Python package `uncertainties` 3.2.4, in binary64.
- Method B: an independent calculation with mpmath 1.3.0, which finds the derivatives at 50 decimal digits.

Each method has 2,048 arithmetic cases and 2,494 math cases.
The math cases include 14 endpoints with an undefined derivative.
Method A skips 232 named components.

| Cases | Largest relative error, method A | Largest relative error, method B |
|---|---|---|
| Arithmetic | `2.12e-15` | `3.16e-15` |
| Math | `9.53e-11` | `9.42e-14` |

The error is the largest one over best guesses, standard deviations and derivatives.
It is an absolute error when the reference is zero.
These are results for the test cases. They are not bounds for each input.
The repository checks make the report again and check the tolerances.

These documents give the separate contracts: [method exclusions](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/oracle-math.md#replay-contract), [function validation](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation/README.md), [fixed-size replay](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/f32.md) and [Monte Carlo checks](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/monte-carlo.md).

## Sources

- The first-order method and the definitions follow JCGM 100:2008 (the GUM, *Guide to the Expression of Uncertainty in Measurement*).
- The Monte Carlo method follows JCGM 101:2008 (propagation of distributions using a Monte Carlo method).
- The derivative rules and the behaviour match the Python package `uncertainties` 3.2.4 (BSD-3-Clause licence).
- The accuracy checks use mpmath 1.3.0 (BSD-3-Clause licence).
- The math functions come from the Rust crate `libm`.

[PROVENANCE.md](https://github.com/ricemath/ricemath-uncertain/blob/main/PROVENANCE.md) gives the details: each source, its licence, its locator and how it was read.
[CITATION.cff](https://github.com/ricemath/ricemath-uncertain/blob/main/CITATION.cff) holds the citation data of this crate.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md) has more.

- **Unreleased:** The SIMD kernels now need the opt-in feature `simd`. The default scalar build forbids unsafe code.
- **0.1.1 (2026-12-08):** The crate `ricemath-uncertain` is on crates.io.
- **0.1.0 (2026-12-08):** First release.
  - `Uncertain` values with first-order propagation, full correlation tracking, and the math functions of one and two values.
  - Feature `mc`: Monte Carlo check (`monte_carlo`, `McResult`) with a built-in generator. It gives the same result for the same seed.
  - `UncertainN<T, N>` for `f32` and `f64`: fixed size, `no_std` without `alloc`.
  - Batch functions for slices, covariance, correlated inputs and a validation report.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
