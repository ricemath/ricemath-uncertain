# ricemath-uncertain

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

Sources and methods: 94 of 99 public functions have a complete entry (see [the bibliography](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/bibliography.md)). <!-- bibliography -->

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres. You then know how much paint or floor board to buy.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. The library works in Rust, and you can use it from other languages.

Key facts:

- The crate supports `no_std` without the default feature `std`.
- `UncertainN` uses no allocation.
- The default build has no unsafe code.
- `UncertainN` supports `f32` and `f64`. `Uncertain` uses `f64`.
- All transcendental math goes through `libm`, so results have the same bits on every platform.
- Ada: a native Ada 2022 port for Alire. It is not on the Alire index yet; build it from the source steps on [the Ada page](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md).
- It uses GUM first-order propagation with correlation tracking. It also uses JCGM 101 Monte Carlo propagation of distributions.


## Install

Run this command in your project:

```sh
cargo add ricemath-uncertain
```

Or add this line under `[dependencies]` in `Cargo.toml`:

```toml
ricemath-uncertain = "0.1"
```

- **Supported Rust versions:** Rust 1.85 or newer (edition 2024).
- **Supported platforms:** all platforms that Rust supports, also `no_std`. For `no_std`, set `default-features = false`.
- **Releases:** all releases are on crates.io. The list of releases is in [CHANGELOG.md](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md).

Import what you need at the top of your file:

```rust
# #[cfg(feature = "alloc")]
use ricemath_uncertain::{Uncertain, UncertainError};
```

Other languages use the same library through other packages:

- Python: run `pip install pyrmathuncertain`. See [the Python page](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md).
- JavaScript: run `npm install @ricemath/uncertain`. See [the JavaScript page](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md).
- Go: run `go get ricemath.com/uncertain@v0.1.2`. You can also build from a checkout of this repository. See [docs/go.md](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/go.md).
- Perl: run `cpanm Math::RiceMath::Uncertain`. See [the Perl page](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md).
- C, MATLAB and Octave, Excel: in this repository, in no package registry. Build from a checkout. See [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md), [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md), [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) and [Excel XLL](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel-xll.md).


## Quick start

This program gets a result. The area of a board comes from two measured sides. The repeated input shows cancellation: a value minus itself has no uncertainty.

```rust
# #[cfg(feature = "alloc")]
use ricemath_uncertain::Uncertain;

# #[cfg(feature = "alloc")]
fn main() -> Result<(), ricemath_uncertain::UncertainError> {
    let length = Uncertain::new(10.0, 0.5)?;
    let width = Uncertain::new(3.0, 0.2)?;
    let area = &length * &width;
    println!(
        "area = {:.2} +/- {:.2} m²",
        area.nominal(),
        area.std_dev()
    );
    let repeated = &length - length.clone();
    println!(
        "length - length = {} +/- {}",
        repeated.nominal(),
        repeated.std_dev()
    );
    Ok(())
}
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
area = 30.00 +/- 2.50 m²
length - length = 0 +/- 0
```

This program shows an error. A standard deviation cannot be negative.

```rust
# #[cfg(feature = "alloc")]
use ricemath_uncertain::Uncertain;

# #[cfg(feature = "alloc")]
fn main() -> Result<(), ricemath_uncertain::UncertainError> {
    match Uncertain::new(10.0, -0.5) {
        Ok(length) => println!("length = {}", length.nominal()),
        Err(error) => println!("error: {error}"),
    }
    Ok(())
}
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
error: standard deviation must be nonnegative and not NaN
```

A clone of an `Uncertain` keeps its input identities. Each call to `Uncertain::new` creates an independent input. You can use `+`, `-`, `*`, `/` and negation with uncertain values and scalars. If the model is nonlinear across the input distributions, use Monte Carlo to check the linear approximation.


## Functions

The crate has no unit types. Use consistent units. `U` and `V` are the units of two inputs. "None" means dimensionless. A returned uncertainty has the same unit as its nominal value. Variances use squared units. Derivatives use output units divided by input units.

Use `Uncertain` (feature `alloc`, `f64`) or `UncertainN<T, N>` (all feature sets, `f32` and `f64`). Both have `nominal`, `std_dev`, `variance` and `derivatives`. `UncertainN` also has the methods `covariance` and `correlation`, and the methods `exp`, `exp2`, `exp_m1`, `ln`, `ln_1p`, `log10`, `log2`, `log`, `sqrt`, `cbrt`, `powi`, `powf`, `pow`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, `abs`, `hypot`, `erf`, `erfc` and `gamma`. For `Uncertain`, use the free functions `erf`, `erfc` and `gamma`. Keep each index and its deviation the same through a calculation with `UncertainN::input`.

- Trigonometric inputs and inverse trigonometric outputs use radians.
- Logarithms, exponentials, hyperbolic functions and special functions use dimensionless arguments.
- Powers and roots change the units.
- `abs` and `hypot` keep the units.
- `atan2` takes two inputs with the same units.

The [derivative domains](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/derivatives.md) give the rules for each method.

This list is the index. Each name links to its section.


**Make and read uncertain numbers**

- [`Uncertain::new`](#uncertainnew): Makes a measured value from your best guess and its uncertainty.
- [`Uncertain::exact`](#uncertainexact): Makes a constant that has no uncertainty.
- [`Uncertain::nominal`](#uncertainnominal): Tells you the best guess of a value.
- [`Uncertain::std_dev`](#uncertainstd_dev): Tells you how uncertain a value is.
- [`Uncertain::variance`](#uncertainvariance): Tells you the spread of a value as a squared number.
- [`Uncertain::derivatives`](#uncertainderivatives): Tells you which inputs a value depends on, and how strongly.

**Combine values**

- [`Uncertain::powi`](#uncertainpowi): Raises a value to a whole-number power.
- [`Uncertain::powf`](#uncertainpowf): Raises a value to a fixed real power.
- [`Uncertain::pow`](#uncertainpow): Raises one uncertain value to the power of another uncertain value.
- [`Uncertain::log`](#uncertainlog): Takes the logarithm of a value to a base that you choose.
- [`Uncertain::atan2`](#uncertainatan2): Finds the angle of a point from its two coordinates.
- [`Uncertain::hypot`](#uncertainhypot): Finds the length of the long side of a right triangle from the two short sides.
- [`Uncertain::abs`](#uncertainabs): Gives the size of a value and drops its sign.

**Math functions of one value**

- [`Uncertain::exp`](#uncertainexp): Finds e raised to the value.
- [`Uncertain::exp2`](#uncertainexp2): Finds 2 raised to the value.
- [`Uncertain::exp_m1`](#uncertainexp_m1): Finds e raised to the value, minus 1, exact for small values.
- [`Uncertain::ln`](#uncertainln): Finds the natural logarithm of the value.
- [`Uncertain::ln_1p`](#uncertainln_1p): Finds the natural logarithm of 1 plus the value, exact for small values.
- [`Uncertain::log10`](#uncertainlog10): Finds the logarithm to base 10 of the value.
- [`Uncertain::log2`](#uncertainlog2): Finds the logarithm to base 2 of the value.
- [`Uncertain::sqrt`](#uncertainsqrt): Finds the square root of the value.
- [`Uncertain::cbrt`](#uncertaincbrt): Finds the cube root of the value.
- [`Uncertain::sin`](#uncertainsin): Finds the sine of an angle.
- [`Uncertain::cos`](#uncertaincos): Finds the cosine of an angle.
- [`Uncertain::tan`](#uncertaintan): Finds the tangent of an angle.
- [`Uncertain::asin`](#uncertainasin): Finds the angle whose sine is the value.
- [`Uncertain::acos`](#uncertainacos): Finds the angle whose cosine is the value.
- [`Uncertain::atan`](#uncertainatan): Finds the angle whose tangent is the value.
- [`Uncertain::sinh`](#uncertainsinh): Finds the hyperbolic sine of the value.
- [`Uncertain::cosh`](#uncertaincosh): Finds the hyperbolic cosine of the value.
- [`Uncertain::tanh`](#uncertaintanh): Finds the hyperbolic tangent of the value.
- [`Uncertain::asinh`](#uncertainasinh): Finds the inverse hyperbolic sine of the value.
- [`Uncertain::acosh`](#uncertainacosh): Finds the inverse hyperbolic cosine of the value.
- [`Uncertain::atanh`](#uncertainatanh): Finds the inverse hyperbolic tangent of the value.

**Special functions**

- [`erf`](#erf): Finds the error function, which gives the chance that a normal measurement falls within a range.
- [`erfc`](#erfc): Finds the complementary error function, which is one minus the error function.
- [`gamma`](#gamma): Finds the gamma function, which extends the factorial to real numbers.

**Shared inputs and covariance**

- [`covariance`](#covariance): Tells you how much two results move together.
- [`correlation`](#correlation): Tells you how strongly two results move together, as a number from -1 to 1.
- [`covariance_matrix`](#covariance_matrix): Gives a table of how every pair in a list of results moves together.
- [`correlated_values`](#correlated_values): Makes a set of measured values that you know move together.

**Numeric propagation**

- [`Uncertain::propagate_numeric`](#uncertainpropagate_numeric): Carries uncertainty through any formula that you write as a Rust function.

**Fixed-size values**

- [`UncertainN::input`](#uncertainninput): Makes a measured value for a fixed-size calculation.
- [`UncertainN::exact`](#uncertainnexact): Makes a constant for a fixed-size calculation.
- [`UncertainN::correlated`](#uncertainncorrelated): Makes a set of fixed-size values that move together, from a covariance table.
- [`UncertainN::propagate`](#uncertainnpropagate): Carries uncertainty through a formula that you write with dual numbers (numbers that carry their slope).
- [`UncertainN::propagate_many`](#uncertainnpropagate_many): Like `propagate`, but the formula gives several results.

**Batch functions**

- [`add_batch`](#add_batch): Adds two lists of values, item by item.
- [`sub_batch`](#sub_batch): Subtracts two lists of values, item by item.
- [`mul_batch`](#mul_batch): Multiplies two lists of values, item by item.
- [`div_batch`](#div_batch): Divides two lists of values, item by item.
- [`covariance_batch`](#covariance_batch): Finds how pairs of items move together, item by item.
- [`variance_batch`](#variance_batch): Finds the spread of each item in a list.
- [`batch_kernel`](#batch_kernel): Tells you which fast code the batch functions use on this machine.

**Monte Carlo check**

- [`monte_carlo`](#monte_carlo): Tries many random inputs through your formula.
- [`McResult::agrees_with`](#mcresultagrees_with): Tells you if the quick method and the Monte Carlo method give the same spread.

**Words to know**

- **Uncertainty:** a number that tells you how far a value can be from the truth.
- **Nominal value:** the best guess of a measured value.
- **Standard deviation:** the usual size of the error. It is the measure of uncertainty in this library.
- **Variance:** the standard deviation multiplied by itself.
- **Covariance:** a number that tells you how much two values change together.
- **Correlation:** the covariance scaled to a number from -1 to 1.
- **Derivative:** how fast a result changes when an input changes. It is the slope.
- **Propagation:** carrying the uncertainty of the inputs through a formula to the result.
- **First order:** a method that treats the formula as a straight line near the input. It is good when the uncertainty is small.
- **Monte Carlo:** a check that tries many random inputs.
- **Dual number:** a number that carries its own slope.
- **Cholesky factorisation:** a way to split a covariance table so that you can make values that move together.
- **Positive semidefinite:** a property of a covariance table. It means that no direction has a negative spread.
- **Kernel:** a block of fast code that does many calculations at once.
- **Slice:** a list of values in one block of memory.

### `Uncertain::new`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

**Call:**

```rust,ignore
pub fn new(
    nominal: f64,
    std_dev: f64,
) -> Result<Uncertain, UncertainError>
```

**Inputs:**

- `nominal`: type `f64`; unit any unit U. The best guess, in any unit. Limits: Any `f64` number.
- `std_dev`: type `f64`; unit same as the value. The uncertainty (standard deviation), in the same unit. Limits: It must be zero or more, and not NaN.

**Result:** Type `Result<Uncertain, UncertainError>`. A new uncertain number that is independent of all others.

**Errors:** `std_dev` is negative or NaN (error `InvalidStdDev`). It also fails if all input identities are used (`VarIdExhausted`). Correct the input that the message names.

`UncertainError` is an enum of the errors of this crate: `InvalidStdDev` (a standard deviation is negative or NaN), `DimensionMismatch` (the covariance table has the wrong size), `NonFiniteCovariance` (a covariance entry is not finite), `NotSymmetric` (the covariance table is not symmetric), `NotPositiveSemidefinite` (the covariance table has a direction with a negative spread) and `VarIdExhausted` (all input identities are used).

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let length = Uncertain::new(10.0, 0.5)?;
println!("{} +/- {}", length.nominal(), length.std_dev());
println!("{:?}", Uncertain::new(1.0, -0.5).err());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
10 +/- 0.5
Some(InvalidStdDev)
```

**Method:** It stores the value, and gives the value a new identity with derivative 1.

### `Uncertain::exact`

**In plain words:** Makes a constant that has no uncertainty. Use it for a number that you know exactly, such as a conversion factor.

**Call:**

```rust,ignore
pub fn exact(value: f64) -> Uncertain
```

**Inputs:**

- `value`: type `f64`; unit any unit U. The number, in any unit. Limits: Any `f64`, also infinity and NaN.

**Result:** Type `Uncertain`. An uncertain number with uncertainty zero.

**Errors:** It does not fail.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let factor = Uncertain::exact(2.54);
println!("{} +/- {}", factor.nominal(), factor.std_dev());
# Ok(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
2.54 +/- 0
```

**Method:** It stores the value with no input identity.

### `Uncertain::from_fraction`

**In plain words:** Makes a constant from an exact fraction such as 1/3. Use it to scale a measured value by an exact ratio.

**Call:**

```rust,ignore
pub fn from_fraction(fraction: Fraction) -> Option<Uncertain>
```

**Inputs:**

- `fraction`: type `Fraction`; unit none, a pure ratio. An exact fraction. Limits: Its `Fraction::to_float` must give a number, or the result is `None`.

**Result:** Type `Option<Uncertain>`. A constant with uncertainty zero. The value is rounded one time, so it can differ from the fraction by one rounding.

**Errors:** `None` when `Fraction::to_float` gives `None`.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{Fraction, Uncertain};
let length = Uncertain::new(9.0, 0.3)?; // metres
let one_third = Fraction::new(1, 3).unwrap();
let third = Uncertain::from_fraction(one_third).unwrap();
let part = length * third;
println!("{:.1} +/- {:.1}", part.nominal(), part.std_dev());
# Ok(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
3.0 +/- 0.1
```

**Method:** It rounds the fraction one time and stores it with no input identity.

### `Uncertain::nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

**Call:**

```rust,ignore
pub fn nominal(&self) -> f64
```

**Inputs:**

- `self`: type `&Uncertain`; unit the unit of the value. The value that you call it on. Limits: none.

**Result:** Type `f64`. The best guess, in the unit of the value.

**Errors:** It does not fail.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let length = Uncertain::new(10.0, 0.5)?;
println!("{}", length.nominal());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
10
```

**Method:** It returns the stored value.

### `Uncertain::std_dev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

**Call:**

```rust,ignore
pub fn std_dev(&self) -> f64
```

**Inputs:**

- `self`: type `&Uncertain`; unit the unit of the value. The value that you call it on. Limits: none.

**Result:** Type `f64`. The standard deviation, in the unit of the value. It is zero or more, or NaN if an input was NaN.

**Errors:** It does not fail.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let length = Uncertain::new(10.0, 0.5)?;
println!("{}", length.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.5
```

**Method:** It combines the stored derivatives with the input uncertainties, as a square root of a sum of squares.

### `Uncertain::variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

**Call:**

```rust,ignore
pub fn variance(&self) -> f64
```

**Inputs:**

- `self`: type `&Uncertain`; unit the unit of the value. The value that you call it on. Limits: none.

**Result:** Type `f64`. The variance, in the square of the unit of the value.

**Errors:** It does not fail.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let length = Uncertain::new(10.0, 0.5)?;
println!("{}", length.variance());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.25
```

**Method:** It is the covariance of the value with itself.

### `Uncertain::derivatives`

**In plain words:** Tells you which inputs a value depends on, and how strongly. Use it to find which input adds most to the uncertainty.

**Call:**

```rust,ignore
pub fn derivatives(
    &self,
) -> impl ExactSizeIterator<Item = (VarId, f64)> + '_
```

**Inputs:**

- `self`: type `&Uncertain`; unit the unit of the value. The value that you call it on. Limits: none.

**Result:** Type `impl ExactSizeIterator<Item = (VarId, f64)> + '_`. A list of pairs. Each pair has an input identity (`VarId`) and the slope of the value for that input.

`VarId` is a struct that names one independent input. You can copy it, compare it, sort it and use it as a hash key. It has no public field.

**Errors:** It does not fail.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let length = Uncertain::new(10.0, 0.5)?;
let width = Uncertain::new(3.0, 0.2)?;
let area = &length * &width;
for (_, slope) in area.derivatives() {
    println!("{slope}");
}
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
3
10
```

**Method:** It returns the stored first-order derivatives.

### `Uncertain::powi`

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

**Call:**

```rust,ignore
pub fn powi(&self, argument: i32) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit any unit U. The value that you call it on. Limits: none.
- `argument`: type `i32`; unit none. The exponent, a whole number (`i32`). Limits: none.

**Result:** Type `Uncertain`. An uncertain number. Unit: U^n.

**Errors:** The value is zero and the exponent is negative, or the result is out of range. The result is then infinite or NaN. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(3.0, 0.1)?;
let y = x.powi(2);
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
9.0000 +/- 0.6000
```

**Method:** It multiplies the uncertainty by n times the value to the power n-1.

### `Uncertain::powf`

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

**Call:**

```rust,ignore
pub fn powf(&self, argument: f64) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit any unit U. The value that you call it on. Limits: none.
- `argument`: type `f64`; unit none. The exponent, any `f64`, with no uncertainty. Limits: none.

**Result:** Type `Uncertain`. An uncertain number. Unit: U^n.

**Errors:** The value is negative and the exponent is not a whole number, or the value is zero and the exponent is negative. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(4.0, 0.1)?;
let y = x.powf(0.5);
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
2.0000 +/- 0.0250
```

**Method:** It uses the derivative n times x to the power n-1.

### `Uncertain::pow`

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

**Call:**

```rust,ignore
pub fn pow(&self, rhs: &Uncertain) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none. The value that you call it on. Limits: none.
- `rhs`: type `&Uncertain`; unit none. The exponent, an uncertain number. Limits: none.

**Result:** Type `Uncertain`. An uncertain number. Unit: none.

**Errors:** The power is undefined, for example a negative base with a fraction as exponent. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let a = Uncertain::new(2.0, 0.05)?;
let b = Uncertain::new(3.0, 0.1)?;
let y = a.pow(&b);
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
8.0000 +/- 0.8170
```

**Method:** It adds the derivative for the base and the derivative for the exponent.

### `Uncertain::log`

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

**Call:**

```rust,ignore
pub fn log(&self, argument: f64) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none. The value that you call it on. Limits: none.
- `argument`: type `f64`; unit none. The base, a positive `f64` that is not 1. Limits: none.

**Result:** Type `Uncertain`. An uncertain number. Unit: none.

**Errors:** The value is zero or negative, or the base is not valid. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(8.0, 0.1)?;
let y = x.log(2.0);
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
3.0000 +/- 0.0180
```

**Method:** It divides the natural logarithm of the value by the natural logarithm of the base.

### `Uncertain::atan2`

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

**Call:**

```rust,ignore
pub fn atan2(&self, rhs: &Uncertain) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit any unit U, same for both. The value that you call it on. Limits: none.
- `self`: type —; unit any unit U, same for both. The y coordinate, in any unit. Limits: none.
- `rhs`: type `&Uncertain`; unit any unit U, same for both. The x coordinate, in the same unit. Limits: none.

**Result:** Type `Uncertain`. The angle in radians, from -pi to pi. Unit: radians.

**Errors:** Both coordinates are zero. The slope is then NaN. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let a = Uncertain::new(1.0, 0.02)?;
let b = Uncertain::new(2.0, 0.02)?;
let y = a.atan2(&b);
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.4636 +/- 0.0089
```

**Method:** It uses the partial derivatives of the two-argument arc tangent.

### `Uncertain::hypot`

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

**Call:**

```rust,ignore
pub fn hypot(&self, rhs: &Uncertain) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit any unit U, same for both. The value that you call it on. Limits: none.
- `self`: type —; unit any unit U, same for both. One side, in any unit. Limits: none.
- `rhs`: type `&Uncertain`; unit any unit U, same for both. The other side, in the same unit. Limits: none.

**Result:** Type `Uncertain`. The length, in the same unit. Unit: U.

**Errors:** Both sides are zero. The slope is then NaN. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let a = Uncertain::new(3.0, 0.05)?;
let b = Uncertain::new(4.0, 0.05)?;
let y = a.hypot(&b);
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
5.0000 +/- 0.0500
```

**Method:** It uses the partial derivatives of the square root of the sum of squares.

### `Uncertain::abs`

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

**Call:**

```rust,ignore
pub fn abs(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit any unit U. The value that you call it on. Limits: none.

**Result:** Type `Uncertain`. An uncertain number that is zero or more. Unit: U.

**Errors:** The value is exactly zero. The slope there is not defined, so the result can be NaN. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(-3.0, 0.01)?;
let y = x.abs();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
3.0000 +/- 0.0100
```

**Method:** It copies the value and changes the sign of the derivatives if the value is negative.

### `Uncertain::exp`

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn exp(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none (dimensionless). The value that you call it on. Limits: Must be any real number.

**Result:** Type `Uncertain`. An uncertain number. Unit: none (dimensionless).

**Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(1.0, 0.01)?;
let y = x.exp();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
2.7183 +/- 0.0272
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::exp2`

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn exp2(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none (dimensionless). The value that you call it on. Limits: Must be any real number.

**Result:** Type `Uncertain`. An uncertain number. Unit: none (dimensionless).

**Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(3.0, 0.01)?;
let y = x.exp2();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
8.0000 +/- 0.0555
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::exp_m1`

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn exp_m1(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none (dimensionless). The value that you call it on. Limits: Must be any real number.

**Result:** Type `Uncertain`. An uncertain number. Unit: none (dimensionless).

**Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01)?;
let y = x.exp_m1();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.6487 +/- 0.0165
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::ln`

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn ln(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none (dimensionless). The value that you call it on. Limits: Must be greater than zero.

**Result:** Type `Uncertain`. An uncertain number. Unit: none (dimensionless).

**Errors:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(2.0, 0.01)?;
let y = x.ln();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.6931 +/- 0.0050
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::ln_1p`

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn ln_1p(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none (dimensionless). The value that you call it on. Limits: Must be greater than -1.

**Result:** Type `Uncertain`. An uncertain number. Unit: none (dimensionless).

**Errors:** The value is not greater than -1. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01)?;
let y = x.ln_1p();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.4055 +/- 0.0067
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::log10`

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn log10(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none (dimensionless). The value that you call it on. Limits: Must be greater than zero.

**Result:** Type `Uncertain`. An uncertain number. Unit: none (dimensionless).

**Errors:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(100.0, 0.01)?;
let y = x.log10();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
2.0000 +/- 0.0000
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::log2`

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn log2(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none (dimensionless). The value that you call it on. Limits: Must be greater than zero.

**Result:** Type `Uncertain`. An uncertain number. Unit: none (dimensionless).

**Errors:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(8.0, 0.01)?;
let y = x.log2();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
3.0000 +/- 0.0018
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::sqrt`

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn sqrt(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit any unit U. The value that you call it on. Limits: Must be zero or more.

**Result:** Type `Uncertain`. An uncertain number. Unit: U^(1/2).

**Errors:** The value is not zero or more. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(16.0, 0.01)?;
let y = x.sqrt();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
4.0000 +/- 0.0013
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::cbrt`

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn cbrt(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit any unit U. The value that you call it on. Limits: Must be any real number.

**Result:** Type `Uncertain`. An uncertain number. Unit: U^(1/3).

**Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(27.0, 0.01)?;
let y = x.cbrt();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
3.0000 +/- 0.0004
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::sin`

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn sin(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit radians. The value that you call it on. Limits: Must be any angle in radians.

**Result:** Type `Uncertain`. An uncertain number. Unit: none.

**Errors:** The value is not any angle in radians. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01)?;
let y = x.sin();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.4794 +/- 0.0088
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::cos`

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn cos(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit radians. The value that you call it on. Limits: Must be any angle in radians.

**Result:** Type `Uncertain`. An uncertain number. Unit: none.

**Errors:** The value is not any angle in radians. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01)?;
let y = x.cos();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.8776 +/- 0.0048
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::tan`

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn tan(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit radians. The value that you call it on. Limits: Must be any angle in radians, but not near an odd multiple of pi/2.

**Result:** Type `Uncertain`. An uncertain number. Unit: none.

**Errors:** The value is not any angle in radians, but not near an odd multiple of pi/2. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01)?;
let y = x.tan();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.5463 +/- 0.0130
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::asin`

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn asin(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none. The value that you call it on. Limits: Must be -1 to 1.

**Result:** Type `Uncertain`. An uncertain number. Unit: radians.

**Errors:** The value is not -1 to 1. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01)?;
let y = x.asin();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.5236 +/- 0.0115
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::acos`

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn acos(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none. The value that you call it on. Limits: Must be -1 to 1.

**Result:** Type `Uncertain`. An uncertain number. Unit: radians.

**Errors:** The value is not -1 to 1. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01)?;
let y = x.acos();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
1.0472 +/- 0.0115
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::atan`

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn atan(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none. The value that you call it on. Limits: Must be any real number.

**Result:** Type `Uncertain`. An uncertain number. Unit: radians.

**Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(1.0, 0.01)?;
let y = x.atan();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.7854 +/- 0.0050
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::sinh`

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn sinh(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none (dimensionless). The value that you call it on. Limits: Must be any real number.

**Result:** Type `Uncertain`. An uncertain number. Unit: none (dimensionless).

**Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(1.0, 0.01)?;
let y = x.sinh();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
1.1752 +/- 0.0154
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::cosh`

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn cosh(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none (dimensionless). The value that you call it on. Limits: Must be any real number.

**Result:** Type `Uncertain`. An uncertain number. Unit: none (dimensionless).

**Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(1.0, 0.01)?;
let y = x.cosh();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
1.5431 +/- 0.0118
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::tanh`

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn tanh(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none (dimensionless). The value that you call it on. Limits: Must be any real number.

**Result:** Type `Uncertain`. An uncertain number. Unit: none (dimensionless).

**Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01)?;
let y = x.tanh();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.4621 +/- 0.0079
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::asinh`

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn asinh(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none (dimensionless). The value that you call it on. Limits: Must be any real number.

**Result:** Type `Uncertain`. An uncertain number. Unit: none (dimensionless).

**Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(1.0, 0.01)?;
let y = x.asinh();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.8814 +/- 0.0071
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::acosh`

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn acosh(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none (dimensionless). The value that you call it on. Limits: Must be 1 or more.

**Result:** Type `Uncertain`. An uncertain number. Unit: none (dimensionless).

**Errors:** The value is not 1 or more. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(2.0, 0.01)?;
let y = x.acosh();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
1.3170 +/- 0.0058
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Uncertain::atanh`

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn atanh(&self) -> Uncertain
```

**Inputs:**

- `self`: type `&Uncertain`; unit none (dimensionless). The value that you call it on. Limits: Must be greater than -1 and less than 1.

**Result:** Type `Uncertain`. An uncertain number. Unit: none (dimensionless).

**Errors:** The value is not greater than -1 and less than 1. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(0.5, 0.01)?;
let y = x.atanh();
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.5493 +/- 0.0133
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn erf(value: &Uncertain) -> Uncertain
```

**Inputs:**

- `value`: type `&Uncertain`; unit none. An uncertain number, any real number. Limits: It has no unit.

**Result:** Type `Uncertain`. An uncertain number.

**Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{Uncertain, erf};
let x = Uncertain::new(0.5, 0.1)?;
let y = erf(&x);
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.5205 +/- 0.0879
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn erfc(value: &Uncertain) -> Uncertain
```

**Inputs:**

- `value`: type `&Uncertain`; unit none. An uncertain number, any real number. Limits: It has no unit.

**Result:** Type `Uncertain`. An uncertain number.

**Errors:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{Uncertain, erfc};
let x = Uncertain::new(0.5, 0.1)?;
let y = erfc(&x);
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.4795 +/- 0.0879
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Call:**

```rust,ignore
pub fn gamma(value: &Uncertain) -> Uncertain
```

**Inputs:**

- `value`: type `&Uncertain`; unit none. An uncertain number, not zero and not a negative whole number. Limits: It has no unit.

**Result:** Type `Uncertain`. An uncertain number.

**Errors:** The value is not not zero and not a negative whole number. The result is then NaN or infinite. No error is returned.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{Uncertain, gamma};
let x = Uncertain::new(3.0, 0.1)?;
let y = gamma(&x);
println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
2.0000 +/- 0.1846
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Call:**

```rust,ignore
pub fn covariance(a: &Uncertain, b: &Uncertain) -> f64
```

**Inputs:**

- `a`: type `&Uncertain`; unit same as the values. An uncertain number. Limits: none.
- `b`: type `&Uncertain`; unit same as the values. An uncertain number. Limits: none.

**Result:** Type `f64`. The covariance, in the unit of `a` times the unit of `b`.

**Errors:** It does not fail. A NaN input gives NaN.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{Uncertain, covariance};
let a = Uncertain::new(10.0, 0.5)?;
let b = Uncertain::new(3.0, 0.25)?;
let sum = &a + &b;
println!("{}", covariance(&a, &sum));
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.25
```

**Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### `correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Call:**

```rust,ignore
pub fn correlation(a: &Uncertain, b: &Uncertain) -> f64
```

**Inputs:**

- `a`: type `&Uncertain`; unit same as the values. An uncertain number. Limits: none.
- `b`: type `&Uncertain`; unit same as the values. An uncertain number. Limits: none.

**Result:** Type `f64`. The correlation coefficient. It has no unit.

**Errors:** It does not fail. A value with zero uncertainty gives NaN.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{Uncertain, correlation};
let a = Uncertain::new(10.0, 0.5)?;
let b = Uncertain::new(3.0, 0.25)?;
let sum = &a + &b;
println!("{:.4}", correlation(&a, &sum));
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.8944
```

**Method:** It divides the covariance by the product of the two standard deviations.

### `covariance_matrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Call:**

```rust,ignore
pub fn covariance_matrix(values: &[Uncertain]) -> Vec<Vec<f64>>
```

**Inputs:**

- `values`: type `&[Uncertain]`; unit same as the values. A slice of uncertain numbers. Limits: It can be empty.

**Result:** Type `Vec<Vec<f64>>`. A square table (list of lists) with one row for each value.

**Errors:** It does not fail.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{Uncertain, covariance_matrix};
let a = Uncertain::new(10.0, 0.5)?;
let b = Uncertain::new(3.0, 0.25)?;
let sum = &a + &b;
let values = [a, sum];
println!("{:?}", covariance_matrix(&values));
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
[[0.25, 0.25], [0.25, 0.3125]]
```

**Method:** It finds the covariance of each pair.

### `correlated_values`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Call:**

```rust,ignore
pub fn correlated_values(
    nominals: &[f64],
    cov: &[Vec<f64>],
) -> Result<Vec<Uncertain>, UncertainError>
```

**Inputs:**

- `nominals`: type `&[f64]`; unit any unit U. The best guesses, any `f64`. Limits: none.
- `cov`: type `&[Vec<f64>]`; unit same as the values. A square table of covariances. Limits: It must be as wide as `nominals`, symmetric and positive semidefinite.

**Result:** Type `Result<Vec<Uncertain>, UncertainError>`. A list of uncertain numbers, one for each nominal.

**Errors:** The table has the wrong size (`DimensionMismatch`), has an entry that is not finite (`NonFiniteCovariance`), is not symmetric (`NotSymmetric`) or is not positive semidefinite (`NotPositiveSemidefinite`). Correct the input that the message names.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{UncertainError, correlated_values, covariance};
let values = correlated_values(
    &[3.0, 2.0],
    &[vec![1.0, 0.5], vec![0.5, 1.0]],
)?;
let [a, b] = values.as_slice() else {
    return Err(UncertainError::DimensionMismatch);
};
println!("{}", covariance(a, b));
println!("{:?}", correlated_values(&[3.0], &[]).err());
Ok::<(), UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.5
Some(DimensionMismatch)
```

**Method:** It splits the table with a Cholesky factorisation and builds each value from shared base inputs.

### `Uncertain::propagate_numeric`

**In plain words:** Carries uncertainty through any formula that you write as a Rust function. Use it when no ready function fits the formula.

**Call:**

```rust,ignore
pub fn propagate_numeric<const K: usize, E, F>(
    inputs: [&Uncertain; K],
    steps: Option<[f64; K]>,
    f: F,
) -> Result<Uncertain, NumericError<E>>
where
    F: FnMut([f64; K]) -> Result<f64, E>,
```

**Inputs:**

- `inputs`: type `[&Uncertain; K]`; unit same as the values. The uncertain inputs, as an array of references. Limits: none.
- `steps`: type `Option<[f64; K]>`; unit same as the input. A small step for each input, or `None` to choose one. Limits: An input that is zero and uncertain needs its own step. A step must be more than zero and finite.
- `f`: type `F`; unit none. Your function. Limits: It takes the numbers and gives a number or your own error.

**Result:** Type `Result<Uncertain, NumericError<E>>`. An uncertain number.

**Errors:** An input is zero and uncertain, and has no step (`StepRequired`). A step is not valid (`InvalidStep`). Your function gives a value that is not finite (`NonFiniteResult`). Your own error is passed on unchanged. Correct the input that the message names.

`NumericError<E>` is an enum with these variants: `StepRequired { index }` (input `index` is zero and uncertain and needs a step), `InvalidStep { index }` (the step of input `index` is not valid), `NonFiniteResult { index, upper }` (your function gave a value that is not finite; `index` is `None` for the centre call, else the input; `upper` is `true` for the call above the point) and `Function(E)` (your own error, unchanged).

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::Uncertain;
let x = Uncertain::new(2.0, 0.1)?;
let y = Uncertain::propagate_numeric([&x], None, |[a]| {
    Ok::<_, ()>(a * a)
});
if let Ok(y) = y {
    println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
}
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
4.0000 +/- 0.4000
```

**Method:** It calls your function at two points near each input, and estimates the slope by the central difference.

### `UncertainN::input`

**In plain words:** Makes a measured value for a fixed-size calculation. Use it for each input that you measured.

**Call:**

```rust,ignore
pub fn input<T: Float, const N: usize>(
    index: usize,
    nominal: T,
    std_dev: T,
) -> Option<UncertainN<T, N>>
```

**Inputs:**

- `index`: type `usize`; unit none. The place of the input. Limits: It must be less than N.
- `nominal`: type `T`; unit any unit U. The best guess, any number. Limits: none.
- `std_dev`: type `T`; unit same as the values. The uncertainty, zero or more, not NaN. Limits: none.

**Result:** Type `Option<UncertainN<T, N>>`. `Some` value, or `None`.

**Errors:** `index` is N or more, or `std_dev` is negative or NaN. The result is `None`.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{UncertainError, UncertainN};
let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
    .ok_or(UncertainError::InvalidStdDev)?;
println!("{} +/- {}", x.nominal(), x.std_dev());
println!("{}", UncertainN::<f64, 1>::input(1, 2.0, 0.1).is_none());
Ok::<(), UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
2 +/- 0.1
true
```

**Method:** It stores the value with derivative 1 in slot `index`.

### `UncertainN::exact`

**In plain words:** Makes a constant for a fixed-size calculation.

**Call:**

```rust,ignore
pub fn exact<T: Float, const N: usize>(value: T) -> UncertainN<T, N>
```

**Inputs:**

- `value`: type `T`; unit any unit U. Any number. Limits: none.

**Result:** Type `UncertainN<T, N>`. A value with uncertainty zero.

**Errors:** It does not fail.

**Example:**

```rust
use ricemath_uncertain::UncertainN;
let c = UncertainN::<f64, 1>::exact(2.0);
println!("{} +/- {}", c.nominal(), c.std_dev());
```

```text
2 +/- 0
```

**Method:** It stores the value with all derivatives zero.

### `UncertainN::correlated`

**In plain words:** Makes a set of fixed-size values that move together, from a covariance table.

**Call:**

```rust,ignore
pub fn correlated<T: Float, const N: usize>(
    nominals: [T; N],
    cov: [[T; N]; N],
) -> Option<[UncertainN<T, N>; N]>
```

**Inputs:**

- `nominals`: type `[T; N]`; unit any unit U. N best guesses. Limits: none.
- `cov`: type `[[T; N]; N]`; unit same as the values. An N by N table. Limits: It must be finite, symmetric and positive semidefinite.

**Result:** Type `Option<[UncertainN<T, N>; N]>`. `Some` array of N values, or `None`.

**Errors:** An entry is not finite, the table is not symmetric, or it is not positive semidefinite. The result is `None`.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{UncertainError, UncertainN};
let values = UncertainN::<f64, 2>::correlated(
    [3.0, 2.0],
    [[1.0, 0.5], [0.5, 1.0]],
);
let Some([a, b]) = values else {
    return Err(UncertainError::NotSymmetric);
};
println!("{}", a.covariance(&b));
Ok::<(), UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
0.5
```

**Method:** It uses a Cholesky factorisation of the table.

### `UncertainN::propagate`

**In plain words:** Carries uncertainty through a formula that you write with dual numbers (numbers that carry their slope). Use it for a custom formula with exact slopes.

**Call:**

```rust,ignore
pub fn propagate<T: Float, const N: usize, const K: usize, E>(
    inputs: [&UncertainN<T, N>; K],
    f: impl FnOnce([Dual<T, K>; K]) -> Result<Dual<T, K>, E>,
) -> Result<UncertainN<T, N>, E>
```

**Inputs:**

- `inputs`: type `[&UncertainN<T, N>; K]`; unit same as the values. K fixed-size values, as references. Limits: none.
- `f`: type `impl FnOnce([Dual<T, K>; K]) -> Result<Dual<T, K>, E>`; unit none. Your function on dual numbers. Limits: It gives a dual number or your error.

**Result:** Type `Result<UncertainN<T, N>, E>`. A fixed-size value, or your error.

**Errors:** Your function returns an error. The error is passed on unchanged.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{UncertainError, UncertainN};
let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
    .ok_or(UncertainError::InvalidStdDev)?;
let y = UncertainN::propagate([&x], |[a]| Ok::<_, ()>(a * a));
if let Ok(y) = y {
    println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
}
Ok::<(), UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
4.0000 +/- 0.4000
```

**Method:** It runs your function once, and combines the slopes with the input slopes.

### `UncertainN::propagate_many`

**In plain words:** Like `propagate`, but the formula gives several results. The results keep their shared inputs.

**Call:**

```rust,ignore
pub fn propagate_many<
    T: Float,
    const N: usize,
    const K: usize,
    const M: usize,
    E,
>(
    inputs: [&UncertainN<T, N>; K],
    f: impl FnOnce([Dual<T, K>; K]) -> Result<[Dual<T, K>; M], E>,
) -> Result<[UncertainN<T, N>; M], E>
```

**Inputs:**

- `inputs`: type `[&UncertainN<T, N>; K]`; unit same as the values. K fixed-size values. Limits: none.
- `f`: type `impl FnOnce([Dual<T, K>; K]) -> Result<[Dual<T, K>; M], E>`; unit none. Your function. Limits: It gives M dual numbers or your error.

**Result:** Type `Result<[UncertainN<T, N>; M], E>`. An array of M fixed-size values, or your error.

**Errors:** Your function returns an error. No partial result is given.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{UncertainError, UncertainN};
let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
    .ok_or(UncertainError::InvalidStdDev)?;
let y = UncertainN::propagate_many([&x], |[a]| {
    Ok::<_, ()>([a * a, a + a])
});
if let Ok([square, double]) = y {
    println!("{:.4} {:.4}", square.nominal(), double.nominal());
}
Ok::<(), UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
4.0000 4.0000
```

**Method:** It runs your function once, and combines the slopes for each output.

### `add_batch`

**In plain words:** Adds two lists of values, item by item. Use it for many calculations of the same kind.

**Call:**

```rust,ignore
pub fn add_batch<T: Float, const N: usize>(
    a: &[UncertainN<T, N>],
    b: &[UncertainN<T, N>],
    out: &mut [UncertainN<T, N>],
) -> Result<(), BatchError>
```

**Inputs:**

- `a`: type `&[UncertainN<T, N>]`; unit same as the values. The first slice. Limits: none.
- `b`: type `&[UncertainN<T, N>]`; unit same as the values. The second slice. Limits: none.
- `out`: type `&mut [UncertainN<T, N>]`; unit same as the values. The slice for the results. Limits: none.

**Result:** Type `Result<(), BatchError>`. The results are written to `out`. The function gives `Ok`.

**Errors:** The three slices have different lengths (`LengthMismatch`). Nothing is written then. Correct the input that the message names.

`BatchError` is an enum with one variant: `LengthMismatch { a, b, out }`. The fields are the lengths of the three slices, as `usize`.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{UncertainError, UncertainN, add_batch};
let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
    .ok_or(UncertainError::InvalidStdDev)?;
let a = [x, UncertainN::<f64, 1>::exact(3.0)];
let b = [
    UncertainN::<f64, 1>::exact(1.0),
    UncertainN::<f64, 1>::exact(4.0),
];
let mut out = [UncertainN::<f64, 1>::exact(0.0); 2];
println!("{:?}", add_batch(&a, &b, &mut out));
println!("{:?}", out.map(|v| v.nominal()));
println!("{:?}", out.map(|v| v.std_dev()));
Ok::<(), UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
Ok(())
[3.0, 7.0]
[0.1, 0.0]
```

**Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

### `sub_batch`

**In plain words:** Subtracts two lists of values, item by item. Use it for many calculations of the same kind.

**Call:**

```rust,ignore
pub fn sub_batch<T: Float, const N: usize>(
    a: &[UncertainN<T, N>],
    b: &[UncertainN<T, N>],
    out: &mut [UncertainN<T, N>],
) -> Result<(), BatchError>
```

**Inputs:**

- `a`: type `&[UncertainN<T, N>]`; unit same as the values. The first slice. Limits: none.
- `b`: type `&[UncertainN<T, N>]`; unit same as the values. The second slice. Limits: none.
- `out`: type `&mut [UncertainN<T, N>]`; unit same as the values. The slice for the results. Limits: none.

**Result:** Type `Result<(), BatchError>`. The results are written to `out`. The function gives `Ok`.

**Errors:** The three slices have different lengths (`LengthMismatch`). Nothing is written then. Correct the input that the message names.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{UncertainError, UncertainN, sub_batch};
let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
    .ok_or(UncertainError::InvalidStdDev)?;
let a = [x, UncertainN::<f64, 1>::exact(3.0)];
let b = [
    UncertainN::<f64, 1>::exact(1.0),
    UncertainN::<f64, 1>::exact(4.0),
];
let mut out = [UncertainN::<f64, 1>::exact(0.0); 2];
println!("{:?}", sub_batch(&a, &b, &mut out));
println!("{:?}", out.map(|v| v.nominal()));
println!("{:?}", out.map(|v| v.std_dev()));
Ok::<(), UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
Ok(())
[1.0, -1.0]
[0.1, 0.0]
```

**Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

### `mul_batch`

**In plain words:** Multiplies two lists of values, item by item. Use it for many calculations of the same kind.

**Call:**

```rust,ignore
pub fn mul_batch<T: Float, const N: usize>(
    a: &[UncertainN<T, N>],
    b: &[UncertainN<T, N>],
    out: &mut [UncertainN<T, N>],
) -> Result<(), BatchError>
```

**Inputs:**

- `a`: type `&[UncertainN<T, N>]`; unit same as the values. The first slice. Limits: none.
- `b`: type `&[UncertainN<T, N>]`; unit same as the values. The second slice. Limits: none.
- `out`: type `&mut [UncertainN<T, N>]`; unit same as the values. The slice for the results. Limits: none.

**Result:** Type `Result<(), BatchError>`. The results are written to `out`. The function gives `Ok`.

**Errors:** The three slices have different lengths (`LengthMismatch`). Nothing is written then. Correct the input that the message names.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{UncertainError, UncertainN, mul_batch};
let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
    .ok_or(UncertainError::InvalidStdDev)?;
let a = [x, UncertainN::<f64, 1>::exact(3.0)];
let b = [
    UncertainN::<f64, 1>::exact(1.0),
    UncertainN::<f64, 1>::exact(4.0),
];
let mut out = [UncertainN::<f64, 1>::exact(0.0); 2];
println!("{:?}", mul_batch(&a, &b, &mut out));
println!("{:?}", out.map(|v| v.nominal()));
println!("{:?}", out.map(|v| v.std_dev()));
Ok::<(), UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
Ok(())
[2.0, 12.0]
[0.1, 0.0]
```

**Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

### `div_batch`

**In plain words:** Divides two lists of values, item by item. Use it for many calculations of the same kind.

**Call:**

```rust,ignore
pub fn div_batch<T: Float, const N: usize>(
    a: &[UncertainN<T, N>],
    b: &[UncertainN<T, N>],
    out: &mut [UncertainN<T, N>],
) -> Result<(), BatchError>
```

**Inputs:**

- `a`: type `&[UncertainN<T, N>]`; unit same as the values. The first slice. Limits: none.
- `b`: type `&[UncertainN<T, N>]`; unit same as the values. The second slice. Limits: none.
- `out`: type `&mut [UncertainN<T, N>]`; unit same as the values. The slice for the results. Limits: none.

**Result:** Type `Result<(), BatchError>`. The results are written to `out`. The function gives `Ok`.

**Errors:** The three slices have different lengths (`LengthMismatch`). Nothing is written then. Correct the input that the message names.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{UncertainError, UncertainN, div_batch};
let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
    .ok_or(UncertainError::InvalidStdDev)?;
let a = [x, UncertainN::<f64, 1>::exact(3.0)];
let b = [
    UncertainN::<f64, 1>::exact(1.0),
    UncertainN::<f64, 1>::exact(4.0),
];
let mut out = [UncertainN::<f64, 1>::exact(0.0); 2];
println!("{:?}", div_batch(&a, &b, &mut out));
println!("{:?}", out.map(|v| v.nominal()));
println!("{:?}", out.map(|v| v.std_dev()));
Ok::<(), UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
Ok(())
[2.0, 0.75]
[0.1, 0.0]
```

**Method:** It does the same as the scalar operator, item by item, with a fast kernel if one is on.

### `covariance_batch`

**In plain words:** Finds how pairs of items move together, item by item.

**Call:**

```rust,ignore
pub fn covariance_batch<T: Float, const N: usize>(
    a: &[UncertainN<T, N>],
    b: &[UncertainN<T, N>],
    out: &mut [T],
) -> Result<(), BatchError>
```

**Inputs:**

- `a`: type `&[UncertainN<T, N>]`; unit same as the values. The first slice. Limits: none.
- `b`: type `&[UncertainN<T, N>]`; unit same as the values. The second slice. Limits: none.
- `out`: type `&mut [T]`; unit same as the values. The slice of numbers for the results. Limits: none.

**Result:** Type `Result<(), BatchError>`. The covariances are written to `out`.

**Errors:** The three slices have different lengths (`LengthMismatch`). Correct the input that the message names.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{UncertainError, UncertainN, covariance_batch};
let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
    .ok_or(UncertainError::InvalidStdDev)?;
let a = [x, UncertainN::<f64, 1>::exact(3.0)];
let b = [
    UncertainN::<f64, 1>::exact(1.0),
    UncertainN::<f64, 1>::exact(4.0),
];
let mut out = [0.0; 2];
println!("{:?}", covariance_batch(&a, &b, &mut out));
println!("{:?}", out);
Ok::<(), UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
Ok(())
[0.0, 0.0]
```

**Method:** It computes the covariance of `a[k]` and `b[k]` for each k.

### `variance_batch`

**In plain words:** Finds the spread of each item in a list.

**Call:**

```rust,ignore
pub fn variance_batch<T: Float, const N: usize>(
    values: &[UncertainN<T, N>],
    out: &mut [T],
) -> Result<(), BatchError>
```

**Inputs:**

- `values`: type `&[UncertainN<T, N>]`; unit same as the values. The slice. Limits: none.
- `out`: type `&mut [T]`; unit same as the values. The slice of numbers for the results. Limits: It must have the same length.

**Result:** Type `Result<(), BatchError>`. The variances are written to `out`.

**Errors:** The two slices have different lengths (`LengthMismatch`). Correct the input that the message names.

**Example:**

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{UncertainError, UncertainN, variance_batch};
let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
    .ok_or(UncertainError::InvalidStdDev)?;
let a = [x, UncertainN::<f64, 1>::exact(3.0)];
let mut out = [0.0; 2];
println!("{:?}", variance_batch(&a, &mut out));
println!("{:?}", out);
Ok::<(), UncertainError>(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

```text
Ok(())
[0.010000000000000002, 0.0]
```

**Method:** It is the covariance batch of the slice with itself.

### `batch_kernel`

**In plain words:** Tells you which fast code the batch functions use on this machine. Use it for reports and checks.

**Call:**

```rust,ignore
pub fn batch_kernel() -> &'static str
```

**Inputs:**

None.

**Result:** Type `&'static str`. A name: `x86-64-v3 avx2`, `aarch64 neon` or `scalar`.

**Errors:** It does not fail.

**Example:**

```rust
use ricemath_uncertain::batch_kernel;
let known = ["scalar", "aarch64 neon", "x86-64-v3 avx2"];
println!("{}", known.contains(&batch_kernel()));
```

```text
true
```

**Method:** It reads the kernel that was chosen at build time.

### `monte_carlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**Call:**

```rust,ignore
pub fn monte_carlo(
    inputs: &[Uncertain],
    f: impl Fn(&[f64]) -> f64,
    samples: usize,
    seed: u64,
) -> McResult
```

**Inputs:**

- `inputs`: type `&[Uncertain]`; unit same as the values. The uncertain inputs, as a slice. Limits: It can be empty.
- `f`: type `impl Fn(&[f64]) -> f64`; unit none. Your function. Limits: It takes the numbers and gives one number.
- `samples`: type `usize`; unit none. How many tries. Limits: Use 2 or more.
- `seed`: type `u64`; unit none. Any `u64`. Limits: The same seed gives the same result.

**Result:** Type `McResult`. A `McResult` with the number of samples, mean, standard deviation, and the 2.5 % and 97.5 % points.

`McResult` is a struct with these public fields: `samples` (`usize`, the number of samples), `mean` (`f64`, the mean of the output), `std_dev` (`f64`, the sample standard deviation with divisor `samples - 1`), `low` (`f64`, the 2.5 % point) and `high` (`f64`, the 97.5 % point). The mean and the points have the unit of your function.

**Errors:** It gives NaN in all fields but `samples` when `samples` is 0, or when the covariance of the inputs cannot be factored. No error is returned.

**Example:**

```rust
# #[cfg(feature = "mc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{Uncertain, monte_carlo};
let length = Uncertain::new(2.0, 0.3)?;
let mc = monte_carlo(
    &[length],
    |v| 3.0 * v.iter().sum::<f64>(),
    10_000,
    2026_1129,
);
println!(
    "{} samples, mean {:.2}, std {:.2}",
    mc.samples, mc.mean, mc.std_dev
);
println!("{:.2} to {:.2}", mc.low, mc.high);
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "mc"))]
# fn main() {}
```

```text
10000 samples, mean 5.99, std 0.90
4.21 to 7.75
```

**Method:** It draws from a normal distribution with the covariance of the inputs, and summarises the results of your function.

### `McResult::agrees_with`

**In plain words:** Tells you if the quick method and the Monte Carlo method give the same spread. Use it after `monte_carlo`.

**Call:**

```rust,ignore
pub fn agrees_with(&self, linear: &Uncertain, rel_tol: f64) -> bool
```

**Inputs:**

- `self`: type `&McResult`; unit the unit of the value. The result. Limits: none.
- `linear`: type `&Uncertain`; unit same as the value. The uncertain result from the quick method, in the same unit. Limits: none.
- `rel_tol`: type `f64`; unit none (a fraction). The allowed difference as a fraction of the Monte Carlo spread. Limits: Zero or more, not NaN.

**Result:** Type `bool`. `true` or `false`.

**Errors:** It returns `false` when a value is NaN or the tolerance is NaN.

**Example:**

```rust
# #[cfg(feature = "mc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{Uncertain, monte_carlo};
let length = Uncertain::new(2.0, 0.3)?;
let linear = 3.0 * &length;
let mc = monte_carlo(
    &[length],
    |v| 3.0 * v.iter().sum::<f64>(),
    10_000,
    2026_1129,
);
println!("{}", mc.agrees_with(&linear, 0.05));
Ok::<(), ricemath_uncertain::UncertainError>(())
# }
# #[cfg(not(feature = "mc"))]
# fn main() {}
```

```text
true
```

**Method:** It compares the two standard deviations, and the two means, within the tolerance.

## Errors

- `Uncertain::new` returns `UncertainError::InvalidStdDev` for a negative or NaN standard deviation. It accepts negative zero. It accepts positive infinity, but the propagated results can be nonfinite.
- `Uncertain::new` and `correlated_values` can return `VarIdExhausted` when no input identity is left.
- `Uncertain::exact` creates a value with no uncertain inputs.
- `correlated_values` returns these `UncertainError` variants:

| Error | Input rule |
|---|---|
| `DimensionMismatch` | Matrix dimensions must match the nominals; ragged matrices are invalid. |
| `NonFiniteCovariance` | All covariance entries must be finite. |
| `NotSymmetric` | Covariance must be symmetric within the documented tolerance. |
| `NotPositiveSemidefinite` | Cholesky residuals must satisfy the positive semidefinite check. |

- `correlated_values` accepts empty inputs and singular positive semidefinite matrices. The [core specification](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/core-spec.md) gives the matrix-relative tolerance and residual rules.
- `UncertainN::input` returns `None` for an index outside `0..N`, or a negative or NaN deviation.
- `UncertainN::correlated` returns `None` for a nonfinite, asymmetric or non-positive-semidefinite covariance matrix. The [f32 specification](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/f32.md) gives its tolerance for each type.
- Batch functions return `BatchError::LengthMismatch` when slice lengths differ. They return it before they write output. Empty slices are valid.
- Math domain errors do not return `UncertainError`. The nominal results follow `libm`. An undefined derivative gives a NaN uncertainty. For example, `sqrt` of an uncertain zero has an undefined derivative.
- `monte_carlo` returns NaN summary fields for zero samples. It does the same for an input covariance matrix that it cannot factor. Its standard deviation uses the sample divisor `samples - 1`, so one sample gives a NaN standard deviation. Monte Carlo supports normal input distributions only. Its output is a sample summary. It is not a general accuracy guarantee.


## Number types

`UncertainN` tracks a maximum of `N` declared inputs. The library depends on `libm` and `ricemath-core`. The [f32 replay rule](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/f32.md) separates input rounding from arithmetic error. Do not apply the `f64` tolerances to `f32`.

| Feature selection | Available types and functions |
|---|---|
| Default `std` | Turns on `alloc`. `Uncertain` and the root functions that allocate use `f64`. |
| `default-features = false` | `no_std`, no allocator: `UncertainN<f32, N>`, `UncertainN<f64, N>` and batch functions. |
| No defaults, `features = ["alloc"]` | `no_std` with an allocator: also `Uncertain` and the root functions that allocate. |
| `features = ["mc"]` | Turns on `alloc`, `monte_carlo` and `McResult`. It also works without `std`. |

The batch functions work on slices of `UncertainN`. They do not allocate, and they work without `std`. Their results have the same bits as the scalar operators. The default build uses scalar kernels and forbids unsafe code. To turn on the SIMD kernels (fast code that does many calculations at once), run this command:

```sh
cargo add ricemath-uncertain --features simd
```

The `simd` feature compiles unsafe code only in `src/simd/`. On x86-64, it selects the x86-64-v3 AVX2 kernel at run time. On aarch64, it uses NEON. Other targets use the scalar kernel. `no_std` without the necessary target feature also uses the scalar kernel. The `libm` functions stay scalar. To force the scalar kernel, set `RICEMATH_UNCERTAIN_BATCH_KERNEL=scalar`. See the [measured benchmarks](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/benchmarks.md).


## Accuracy

The [validation report](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation-report.json) records a comparison of `Uncertain` (`f64`) with two independent references:

- The Python package `uncertainties` 3.2.4, in binary64.
- Derivatives from mpmath 1.3.0 at 50 decimal digits.

Each reference has 2,048 arithmetic cases and 2,494 math cases. The math cases include 14 endpoints with an undefined derivative. Only the Python package skips 232 named components.

| Cases | Largest relative error against `uncertainties` | Largest relative error against mpmath |
|---|---|---|
| Arithmetic | `2.12e-15` | `3.16e-15` |
| Math | `9.53e-11` | `9.42e-14` |

The error is the largest one over nominal values, standard deviations and derivatives. It is an absolute error when the reference is zero. These are results for the tested cases. They are not bounds for each input. The repository checks make the report again and check the tolerances in its headers.

These documents give the separate contracts: [exclusions](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/oracle-math.md#replay-contract), [function validation](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation/README.md), [fixed-size replay](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/f32.md) and [Monte Carlo checks](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/monte-carlo.md).


## Sources

The ratio interval (`ratio_interval`) uses the method of Fieller, E. C. (1954), Some Problems in Interval Estimation, Journal of the Royal Statistical Society Series B 16(2), 175-185, doi:10.1111/j.2517-6161.1954.tb00159.x; its text was not read (locator: missing), the formula is derived in `docs/expansion/ratio-interval-rs.md`.

The methods are the GUM first-order propagation (JCGM 100:2008) and the Monte Carlo propagation of distributions (JCGM 101:2008). The derivative rules were checked against the Python package `uncertainties` 3.2.4 (BSD-3-Clause) and against mpmath 1.3.0. [PROVENANCE.md](https://github.com/ricemath/ricemath-uncertain/blob/main/PROVENANCE.md) gives the details: the permitted sources, the licences, and a table of citations with its "Read" column. The table says `none` where a source was not read.


## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md).

**Unreleased**

- Rust: module `ratio` gives honest limits for a ratio of two measured numbers (`ratio_interval`, `ratio_interval_of`); see the guide page `docs/guide/ratio-of-two-measured-numbers.md`.
- JavaScript (wasm) and Excel: `ratioInterval`, `ratioIntervalOf`, `RATIO_INTERVAL` and `RATIO_INTERVAL_OF` give the ratio interval; see the guide page `docs/guide/ratio-of-two-measured-numbers.md`.
- Fortran, MATLAB, COBOL and Excel XLL: `rm_uncertain_ratio_interval` (Fortran, COBOL), `ricemath.uncertain.ratio_interval` (MATLAB) and `UNCERTAIN.RATIO_INTERVAL` (Excel XLL) call the C library; see the guide page `docs/guide/ratio-of-two-measured-numbers.md`.
- SIMD kernels need the opt-in feature `simd`. The default scalar build forbids unsafe code.

**0.1.2 (2026-12-14)**

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- `McResult::agrees_with` now also compares the means. The nominal value must be within `rel_tol` times the Monte Carlo standard deviation of the Monte Carlo mean. Before, it compared only the standard deviations.
- `correlation` now gives exactly 1 for two values that depend on the same inputs in the same way, for example a value and itself. Its result is always between -1 and 1.

**0.1.1 (2026-12-08)**

- Release of the Rust crate `ricemath-uncertain` on crates.io. The Python package `pyrmathuncertain` and the npm package `@ricemath/uncertain` follow in version 0.1.1 on 2026-12-11.

**0.1.0 (2026-12-08)**

- First release of the Rust crate `ricemath-uncertain` on crates.io.
- `Uncertain` values with first-order propagation and full correlation tracking, and the math functions of one and two values.
- Feature `mc`: Monte Carlo check (`monte_carlo`, `McResult`) with a built-in generator that gives the same result for the same seed.
- `UncertainN<T, N>` for `f32` and `f64`: fixed size, `no_std` without `alloc`.
- Batch functions for slices, covariance, correlated inputs and a validation report in `docs/validation-report.json`.


## Help

To report a problem or ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
