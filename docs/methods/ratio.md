# Methods of src/ratio.rs

## ratio_interval

Derivation. Inputs: `a`, `b` with standard uncertainties `ua`, `ub >= 0`, correlation `corr` in `[-1, 1]` and the factor `k > 0` (the unit of `a` over the unit of `b` is the unit of the ratio; `corr` and `k` have no unit). Let `c = corr ua ub` be the covariance. For a trial ratio `r` the quantity `a - r b` has mean 0 if `r` is the true ratio, and variance `ua^2 - 2 r c + r^2 ub^2`. The interval is every `r` with `(a - r b)^2 <= k^2 (ua^2 - 2 r c + r^2 ub^2)`. Expanding gives `A r^2 - 2 B r + C <= 0` with

- `A = b^2 - k^2 ub^2`,
- `B = a b - k^2 c`,
- `C = a^2 - k^2 ua^2`.

The discriminant is `D = B^2 - A C = k^2 (b^2 ua^2 + a^2 ub^2 - 2 a b c) - k^4 (ua^2 ub^2 - c^2)`. With `p = b ua`, `q = a ub`, `m = p - corr q`, `S = m^2 + (1 - corr^2) q^2` (which equals `p^2 + q^2 - 2 corr p q`) and `w = (1 - corr^2) ua^2 ub^2`, this is `D = k^2 (S - k^2 w)`. Cases:

- `A > 0`: the roots `(B -+ sqrt(D))/A` bound the interval (`Bounded`). The value `r = a/b` always satisfies the inequality (its left side is 0), so `D >= 0` here.
- `A < 0` and `D > 0`: the set is outside the roots (`Outside`, with `at_most` and `at_least`).
- `A < 0` and `D <= 0`: the quadratic is never positive, every ratio agrees (`Unlimited`).
- `A = 0`: the inequality is linear, `-2 B r + C <= 0`. For `B > 0` it is `r >= C/(2B)` (`AtLeast`); for `B < 0` it is `r <= C/(2B)` (`AtMost`); for `B = 0` the code returns `Unlimited` (here `C <= 0` follows from `|c| <= ua ub` and `A = B = 0`).

Steps of the code. Checks, in this order: a value that is not finite gives `NonFinite`; `ua` or `ub` below 0 gives `NegativeStdDev`; `corr` outside `[-1, 1]` gives `InvalidCorrelation`; `k <= 0` gives `InvalidFactor`; `b = 0` with `ub = 0` gives `ZeroDenominator`. Scaling: `s_a = max(|a|, ua)` (1 if 0), `s_b = max(|b|, ub)`; the inputs `a/s_a`, `ua/s_a`, `b/s_b`, `ub/s_b` are of order 1, and the roots of the scaled problem are multiplied by `rho = s_a/s_b` (the inequality is unchanged when `a`, `ua` and `b`, `ub` are scaled this way and `r` by `rho`). `A` and `C` are formed as products of two factors `(b - k ub)(b + k ub)` to keep accuracy. `S - k^2 w` is formed from `S` and `w` (sums of squares) instead of `B^2 - A C`, to avoid cancellation. The roots are `t/A` and `C/t` with `t = B + sign(B) k sqrt(max(S - k^2 w, 0))`: the product of the roots is `C/A`, so the second root is `C/t` (0 when `t = 0`), and `t` has no cancellation. The two roots are ordered. The method is that of Fieller; the paper was not read, so the section is a derivation of the interval from the stated inequality.

## RatioInterval::contains

Definition: tests whether the ratio `r` belongs to the set. `Bounded`: `lower <= r <= upper`. `Outside`: `r <= at_most` or `r >= at_least`. `AtMost(x)`: `r <= x`. `AtLeast(x)`: `r >= x`. `Unlimited`: true. A NaN `r` gives false. Bounds are included.

## ratio_interval_of

Definition: the interval for two values of the crate, with `a`, `b` their nominals, `ua`, `ub` their `std_dev` and the covariance `c = covariance(a, b)` (shared inputs). The correlation is `c/ua/ub`, clamped to `[-1, 1]`, and 0 when `ua` or `ub` is not above 0. Then `ratio_interval` is called with `k_factor`. Errors as `ratio_interval`.

## ratio_interval_of_n

Same steps as `ratio_interval_of` for values of `UncertainN<T, N>` (generic float type, fixed storage, covariance from `UncertainN::covariance`).
