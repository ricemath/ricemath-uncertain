# Ratio of two measured numbers

Find honest limits for `a / b` when `b` has a large uncertainty. The usual result `r +/- u` is
symmetric and always has two ends; the true range of a ratio is not symmetric and it can have no end.

## When the usual form is enough

If `u_b / b` is below about 5 %, the usual division of the crate is enough. This is a guide, not a
limit in the code. In a simulation with a nominal 95 % range the usual form held the true ratio in
93.5 % of the cases for a 20 % uncertainty of `b` and in 87 % for 60 %. The interval of this page held it in 95.0 %.

## Worked laboratory example

A sample has a measured mass of 10 g (standard deviation 0.5 g) and a measured volume of 4 mL
(standard deviation 0.8 mL). The two readings are independent. The density is the ratio.

```rust
use ricemath_uncertain::ratio::{RatioInterval, ratio_interval};
let interval = ratio_interval(10.0_f64, 0.5, 4.0, 0.8, 0.0, 1.96)?;
if let RatioInterval::Bounded { lower, upper } = interval {
    println!("density between {lower:.4} and {upper:.4} g/mL");
}
assert!(interval.contains(2.5));
Ok::<(), ricemath_uncertain::ratio::RatioError>(())
```

The same example in C and in Python:

```c
rm_uncertain_ratio_result r;
rm_uncertain_ratio_interval(10.0, 0.5, 4.0, 0.8, 0.0, 1.96, &r);
/* r.kind is RM_UNCERTAIN_RATIO_BOUNDED; r.low and r.high are 1.7657 and 4.1421 */
```

```python
from pyrmathuncertain import ratio_interval

r = ratio_interval(10.0, 0.5, 4.0, 0.8, 0.0, 1.96)
print(r.kind, r.low, r.high)  # Bounded, 1.7657..., 4.1421...
```

Always read the kind first. For `Outside` the two numbers are not a range, and a limit that does not exist is NaN in C and `None` in Python. For values that share inputs use `rm_uncertain_ratio_interval_of` in C and `ratio_interval_of` in Python.

The limits are 1.7657 and 4.1421 g/mL: not symmetric around 2.5. With a volume uncertainty of
2.4 mL the volume may be near 0, so the result is `Outside`: every density from about 1.1387 g/mL up, or below about -14.19 g/mL. Read it as "at least 1.14 g/mL" and
ignore the negative part. With 1 and 1 (both standard deviation 1) the result is `Unlimited`: the data tell nothing.

## The same call in other languages

Go, Ada, JavaScript and Excel have the same call. Read the kind first; a limit that does not exist is NaN in Go, absent in Ada, `null` in JavaScript and empty text in Excel. These languages have no standard fraction type, so a fraction is the division of two exact numbers.

```go
i, err := uncertain.RatioIntervalCall(10, 0.5, 4, 0.8, 0, 1.96) // i.Kind == uncertain.RatioBounded
```

```ada
I := R.Ratio_Interval_Call (10.0, 0.5, 4.0, 0.8, 0.0, 1.96);  --  R is new N.Ratio
```

```js
const i = api.ratioInterval(10, 0.5, 4, 0.8, 0, 1.96); // { kind: 'Bounded', lower, upper, atMost: null, atLeast: null }
```

```text
=UNCERTAIN.RATIO_INTERVAL(10, 0.5, 4, 0.8, 0, 1.96)
```

For two uncertain values with shared inputs use `RatioIntervalOf`, `Ratio_Interval_Of`, `api.ratioIntervalOf` or `UNCERTAIN.RATIO_INTERVAL_OF`.

## R, Java, C# and Perl

R, Java and C# call the C library; Perl is pure Perl with the same steps. Read the kind first; a limit that does not exist is `NA` in R, an empty `OptionalDouble` in Java, `null` in C# and `undef` in Perl. These languages have no fraction type, so a fraction is the division of two exact numbers.

```r
i <- ratio_interval(10, 0.5, 4, 0.8, 0, 1.96)  # i$kind is "Bounded"; i$low, i$high
```

```java
RatioInterval i = Uncertain.ratioInterval(10, 0.5, 4, 0.8, 0, 1.96); // i.kind() == RatioKind.BOUNDED
```

```csharp
RatioResult i = Uncertain.RatioInterval(10.0, 0.5, 4.0, 0.8, 0.0, 1.96); // i.Kind == RatioKind.Bounded
```

```perl
my $i = ratio_interval( 10, 0.5, 4, 0.8, 0, 1.96 );    # $i->{kind} eq 'Bounded'
```

For two uncertain values with shared inputs use `ratio_interval_of`, `Uncertain.ratioIntervalOf`, `Uncertain.RatioIntervalOf` or `ratio_interval_of`.

## Fortran, MATLAB, COBOL and Excel XLL

These four call the C library. Read the kind first; a limit that does not exist is `NaN` in Fortran and MATLAB, a flag of `"N"` beside the limit in COBOL, and the error value #N/A in an Excel XLL cell. These languages have no fraction type, so a fraction is the division of two exact numbers.

```fortran
status = rm_uncertain_ratio_interval(10.0_c_double, 0.5_c_double, 4.0_c_double, 0.8_c_double, &
                                     0.0_c_double, 1.96_c_double, r)  ! r%kind == RM_RATIO_BOUNDED
```

```matlab
r = ricemath.uncertain.ratio_interval(10, 0.5, 4, 0.8, 0, 1.96);  % r.kind is 'Bounded'; r.low, r.high
```

```cobol
CALL "rm_uncertain_ratio_interval" USING BY VALUE A U-A B U-B CORRELATION K
    BY REFERENCE RM-UNCERTAIN-RATIO-RESULT RETURNING RM-STATUS
```

```text
=UNCERTAIN.RATIO_INTERVAL(A1:D1, E1:F1)    (A1:D1 is a, u_a, b, u_b; E1:F1 is correlation, k)
```

For two uncertain values with shared inputs use `rm_uncertain_ratio_interval_of` in Fortran and COBOL and `ricemath.uncertain.ratio_interval_of` in MATLAB. The Excel XLL has no handles: read the correlation with `UNCERTAIN.CORRELATION`.

## Choose k

The inputs are taken as normal. `k = 1.96` gives about 95 %. When a standard deviation comes from a few
readings, use the Student t factor for `k` instead.

## Shared inputs

Use `ratio_interval_of` (feature `alloc`) or `ratio_interval_of_n` with values of the crate: the covariance
comes from the shared inputs. A value divided by itself has both limits 1 when its mean is more than `k`
standard deviations from 0.

## Sources

Fieller, E. C. (1954). Some Problems in Interval Estimation. Journal of the Royal Statistical Society
Series B 16(2), 175-185. doi:10.1111/j.2517-6161.1954.tb00159.x (locator: missing; read: none). The
derivation is in `docs/expansion/ratio-interval-rs.md`.
