# ricemath-orthopoly

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, to find the area under a curve. Engineers, scientists and data analysts use it when they must integrate or fit a smooth curve and do not want to compute it at thousands of points. For example, suppose each computation of your curve takes a long time. A Gauss rule with 5 points lets you compute the curve only 5 times, multiply each result by its factor and add them. For a smooth curve, the sum is very close to the true area. The library works on small devices, makes no memory requests and gives the same result on every platform.

## Words to know

- **polynomial**: A sum of powers of a number, such as 1 + 2x + 3x squared.
- **order**: The highest power in a polynomial; also the position of a polynomial in its family.
- **orthogonal polynomials**: A family of polynomials that do not overlap in a special sense, one for each order.
- **family**: A set of polynomials with one rule, for example the Legendre family.
- **weight**: A function that says how much each point counts in an integral; also the factor in a Gauss rule.
- **derivative**: The slope of a curve at a point.
- **recurrence**: A rule that gives each polynomial from the two before it.
- **monic**: A form of a polynomial where the highest power has the factor 1.
- **quadrature**: The calculation of an area under a curve by a sum of a few values.
- **Gauss rule**: A list of nodes and weights that gives a very good area for few points.
- **node**: A point where you compute your function in a Gauss rule.
- **Clenshaw summation**: A fast, stable way to add a series of polynomials.
- **Golub–Welsch method**: A way to find a Gauss rule from the eigenvalues of a small matrix.
- **Stieltjes procedure**: A way to find recurrence coefficients for a list of weighted points.
- **Lanczos method**: A second way to find these coefficients, which keeps more digits.
- **discrete measure**: A finite list of points, each with a mass.
- **slice**: A list of numbers that the caller makes and gives to a function.
- **`f32` and `f64`**: Number types with about 7 and 16 digits.
- **`MAX_ORDER`**: The largest order that the library accepts: 1,048,576.
- **NaN**: A value that means 'not a number'.

## Polynomial values

Each family has three functions: one for a single value, one for the value and the slope, and one for a whole list of orders.

### legendre_p

**In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### legendre_p_with_derivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### legendre_p_all

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_t

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_t_with_derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_t_all

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_u

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_u_with_derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_u_all

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_h

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_h_with_derivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_h_all

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_he

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_he_with_derivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_he_all

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### laguerre_l

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### laguerre_l_with_derivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### laguerre_l_all

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### gen_laguerre_l

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `alpha` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### gen_laguerre_l_with_derivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `alpha` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### gen_laguerre_l_all

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `alpha` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### gegenbauer_c

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `lambda` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### gegenbauer_c_with_derivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `lambda` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### gegenbauer_c_all

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `lambda` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### jacobi_p

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `alpha` is NaN, infinite or outside its allowed range.
- `beta` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### jacobi_p_with_derivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `alpha` is NaN, infinite or outside its allowed range.
- `beta` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### jacobi_p_all

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `alpha` is NaN, infinite or outside its allowed range.
- `beta` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

**Method:** Each order comes from the two orders before it by the three-term recurrence.

## Recurrence coefficients

A recurrence coefficient pair links one order of a family to the next. You need these pairs to build your own Gauss rule.

### recurrence_coefficients

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

**Inputs:**

- **`family`**: the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). Its shape parameters have no unit. Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0.
- **`k`**: the step. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).

**Result:** A pair `(alpha, beta)` of numbers of the same type as the shape parameters of `family`.

**It fails when:**

- `k` is above `MAX_ORDER`.
- A shape parameter of `family` is NaN, infinite or outside its allowed range.

**Method:** It uses closed formulas for each family.

### recurrence_table

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

**Inputs:**

- **`family`**: the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). Its shape parameters have no unit. Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0.
- **`alpha`**: the list that receives the first number of each pair. It must have 1 or more entries, and at most 1,048,577.
- **`beta`**: the list that receives the second number of each pair. It must have the same length as `alpha`.

**Result:** Nothing. On success, `alpha[k]` and `beta[k]` hold the pair for step `k`.

**It fails when:**

- `alpha` is empty.
- `alpha` has more than 1,048,577 entries.
- `beta` and `alpha` have different lengths.
- A shape parameter of `family` is NaN, infinite or outside its allowed range.

**Method:** It uses closed formulas for each family.

## Gauss rules

A Gauss rule is a list of points (nodes) and factors (weights). To integrate, you compute your function at each node, multiply by its weight and add. The number of nodes is the length of the slice that you give.

### gauss_legendre

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.
- The method does not converge.

**Method:** It refines each node with Newton steps on the Legendre polynomial.

### gauss_chebyshev_t

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.

**Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### gauss_chebyshev_u

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.

**Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### gauss_lobatto_legendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. It needs at least 2 nodes.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.
- `nodes` has exactly 1 entry.
- The Newton steps do not converge in 64 steps. Then the outputs may be partly written.

**Method:** It finds the inner nodes with Newton steps on the slope of a Legendre polynomial.

### gauss_radau_legendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. One node is allowed.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.
- The Newton steps do not converge in 64 steps. Then the outputs may be partly written.

**Method:** It finds the other nodes with Newton steps on a mix of two Legendre polynomials.

### gauss_hermite

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_hermite_e

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_laguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_gen_laguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

**Inputs:**

- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- `alpha` is NaN, infinite or outside its allowed range.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_gegenbauer

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

**Inputs:**

- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- `lambda` is NaN, infinite or outside its allowed range.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_jacobi

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

**Inputs:**

- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- `alpha` or `beta` is NaN, infinite or outside its allowed range.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_from_recurrence

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

**Inputs:**

- **`alpha`**: the first number of each recurrence pair. It has the unit of your variable. Each entry must be finite.
- **`beta`**: the second number of each recurrence pair. Entry 0 is the total mass; it sets the unit of the weights. Each entry must be finite and greater than 0. Give the monic form, not the orthonormal form.
- **`nodes`**, **`weights`** and **`work`**: lists that the caller makes. All five lists must have the same length, from 1 to 1,048,576. The nodes come out sorted.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `alpha` (the first list) is empty.
- The length is above 1,048,576.
- The five lists have different lengths.
- An entry of `alpha` is NaN or infinite, or an entry of `beta` is NaN, infinite or not above 0.
- The method uses more than 30 times the length of QL sweeps, a value overflows, or a node or weight cannot be stored.

**Method:** It finds the nodes as the eigenvalues of a small matrix that the coefficients make (Golub–Welsch method).

## Series sums

A series sum adds many polynomials of one family, each times its own factor. It is the usual way to store a smooth curve.

### chebyshev_series

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

**Inputs:**

- **`coeffs`**: the factor of each polynomial; entry `k` goes with order `k`. They have the unit of the curve. It must have 1 or more entries. Each entry must be finite.
- **`x`**: the point. It has no unit. It must be finite. The accuracy limits hold for `x` from -1 to 1.

**Result:** The value of the sum, as a number of the same type as `x`.

**It fails when:**

- `coeffs` is empty.
- `coeffs` has more than 1,048,577 entries.
- An entry of `coeffs` is NaN or infinite.
- `x` is NaN or infinite.

**Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### legendre_series

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

**Inputs:**

- **`coeffs`**: the factor of each polynomial; entry `k` goes with order `k`. They have the unit of the curve. It must have 1 or more entries. Each entry must be finite.
- **`x`**: the point. It has no unit. It must be finite. The accuracy limits hold for `x` from -1 to 1.

**Result:** The value of the sum, as a number of the same type as `x`.

**It fails when:**

- `coeffs` is empty.
- `coeffs` has more than 1,048,577 entries.
- An entry of `coeffs` is NaN or infinite.
- `x` is NaN or infinite.

**Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

## Discrete measures

A discrete measure is a finite list of points, each with a mass. These two functions find the recurrence coefficients of such a list. You can then feed them to `gauss_from_recurrence`.

### stieltjes

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

**Inputs:**

- **`nodes`**: the points, `N` of them, in the unit of your variable. Each must be finite. `N` is from 1 to 1,048,576.
- **`weights`**: the mass of each point, `N` of them. Each must be finite and greater than 0.
- **`alpha`** and **`beta`**: lists that receive the coefficients. They must have the same length, from 1 up to `N`.
- **`work`**: scratch space of exactly 2 times `N` entries.

**Result:** Nothing. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights`, `alpha`, `beta` or `work` has a wrong length.
- A node is NaN or infinite, or a weight is NaN, infinite or not above 0.
- A residual norm is not above 0 or is not finite. This happens when there are too few different points.

**Method:** It builds each polynomial from the two before it and measures its size with the weights (the discrete Stieltjes procedure).

### lanczos

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

**Inputs:**

- **`nodes`**: the points, `N` of them, in the unit of your variable. Each must be finite. `N` is from 1 to 1,048,576.
- **`weights`**: the mass of each point, `N` of them. Each must be finite and greater than 0.
- **`alpha`** and **`beta`**: lists that receive the coefficients. They must have the same length, from 1 up to `N`.
- **`work`**: scratch space of exactly 2 times `N` entries.

**Result:** Nothing. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights`, `alpha`, `beta` or `work` has a wrong length.
- A node is NaN or infinite, or a weight is NaN, infinite or not above 0.

**Method:** It turns the problem into a matrix and reduces it with plane rotations (the Lanczos method).

## The `Family` type

`Family` names one of the families. Its methods help you check a family before you use it.

### Family::check

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

**Inputs:**

- **`self`**: the family. Shape parameters have no unit. Laguerre and Jacobi need `alpha` greater than -1, and Jacobi needs `beta` greater than -1. Gegenbauer needs `lambda` greater than -1/2 and not 0. All must be finite.

**Result:** Nothing on success.

**It fails when:**

- A shape parameter is NaN, infinite or outside its allowed range.

**Method:** It compares each parameter with its bound.

### Family::support

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

**Inputs:**

- **`self`**: the family.

**Result:** A pair with the low end and the high end of the range. An end can be infinite.

**It fails when:**

- It does not fail. It does not check the parameters.

**Method:** It reads the range from a table of families.

### Family::is_symmetric

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

**Inputs:**

- **`self`**: the family.

**Result:** `true` or `false`.

**It fails when:**

- It does not fail.

**Method:** It reads the answer from a table of families.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
