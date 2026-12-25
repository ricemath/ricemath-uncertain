# Interval of a ratio of two measured numbers (Rust)

Module `src/ratio.rs`. The derivation is written again for this note; no source was read.

## Derivation

Let `a`, `b` be measured with standard deviations `ua`, `ub` and covariance `c = rho ua ub`, taken as
normal. For a candidate ratio `r` the combination `a - r b` has mean 0 if `r` is the true ratio and
variance `ua^2 - 2 r c + r^2 ub^2`. The interval is every `r` with
`(a - r b)^2 <= k^2 (ua^2 - 2 r c + r^2 ub^2)`. Expanding gives `A r^2 - 2 B r + C <= 0` with
`A = b^2 - k^2 ub^2`, `B = a b - k^2 c`, `C = a^2 - k^2 ua^2`, and `D = B^2 - A C`.

`D = k^2 (b^2 ua^2 - 2 a b c + a^2 ub^2 - k^2 (ua^2 ub^2 - c^2))`. The code writes
`b^2 ua^2 - 2 a b c + a^2 ub^2 = (p - rho q)^2 + (1 - rho^2) q^2` with `p = b ua`, `q = a ub`
and `ua^2 ub^2 - c^2 = (1 - rho^2) ua^2 ub^2`: no near-equal subtraction for small uncertainties.

## Kinds

- `A > 0`: `D >= 0` always (the minimum over `a` of the first part is `b^2 ua^2 (1 - rho^2)`, so
  `D / k^2 >= ua^2 (1 - rho^2) A`); the set is `Bounded` between the two roots.
- `A < 0`, `D > 0`: `Outside`, every `r <= at_most` or `r >= at_least`.
- `A < 0`, `D <= 0`: `Unlimited`.
- `A = 0`: `-2 B r + C <= 0`: `AtLeast(C / 2B)` for `B > 0`, `AtMost(C / 2B)` for `B < 0`;
  `B = 0` gives `C <= 0` (since `A = 0` and `B = 0` give `C = k^2 ua^2 (rho^2 - 1)`): `Unlimited`.

## Roots

With `s = sign(B)` and `t = B + s sqrt(D)`: `r1 = t / A`, `r2 = C / t`. This does not subtract
near-equal numbers. If `t = 0` both roots are 0.

## Scaling

With `s_a = max(|a|, ua)` and `s_b = max(|b|, ub)` (`s_a = 1` if both are 0) the scaled inputs
`a/s_a`, `ua/s_a`, `b/s_b`, `ub/s_b` give the same equation for `r' = r s_b / s_a`; every square is of
order 1 or less, so no square overflows or underflows for normal inputs. The limits are multiplied
by `s_a / s_b` at the end.

## Citations (citation rule)

- Fieller, E. C. (1954). Some Problems in Interval Estimation. Journal of the Royal Statistical
  Society Series B 16(2), 175-185. doi:10.1111/j.2517-6161.1954.tb00159.x. The publication data were
  checked in the Crossref register on 2026-12-25 (from the task text); the text was not read.
  Locator: missing. Read: none. The code uses the method of this work (the interval of the ratio from the
  quadratic in `r`); the derivation above is this repository's own.
- Student t factor for `k` from few readings: named as advice only; no source cited.

## Oracle

`tools/oracle/gen_ratio.py` (exact fractions for `A`, `B`, `C`, `D` and the kind; mpmath at 50 digits
for the roots) writes `tests/fixtures/ratio.json`. `tests/ratio.rs` replays each case in `f64` and in
`f32`.

## Scope

`src/ratio.rs` is in `tools/exact_scope.txt`. No unsafe, no allocation in the plain library.
