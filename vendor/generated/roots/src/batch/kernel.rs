//! Scalar lane kernels (the reference for the vector kernels): one solver iteration up to the
//! evaluation, in the operation order of `src/bisect.rs` and `src/chandrupatla.rs`.
//! `next` is written only where `code` is [`CONTINUE`]; `options.max_iter` is not read.

use crate::float::{Float, max as mx, min as mn};
use crate::options::Options;

pub(crate) const CONTINUE: u8 = 0;
pub(crate) const TOLERANCE: u8 = 1;
pub(crate) const NO_PROGRESS: u8 = 2;

pub(crate) fn bisect_propose<T: Float>(
    [lo, hi, f_lo, f_hi]: [&[T]; 4],
    options: &Options<T>,
    next: &mut [T],
    code: &mut [u8],
) {
    let inputs = lo.iter().zip(hi).zip(f_lo).zip(f_hi);
    for ((((&lo, &hi), &f_lo), &f_hi), (next, code)) in inputs.zip(next.iter_mut().zip(code)) {
        let x = if f_lo.abs() <= f_hi.abs() { lo } else { hi };
        let m = crate::float::midpoint(lo, hi);
        *code = if options.converged(lo, hi, x) {
            TOLERANCE
        } else if !(lo < m && m < hi) {
            NO_PROGRESS
        } else {
            *next = m;
            CONTINUE
        };
    }
}

pub(crate) fn chandrupatla_propose<T: Float>(
    [a, b, c, fa, fb, fc]: [&[T]; 6],
    options: &Options<T>,
    next: &mut [T],
    code: &mut [u8],
) {
    let inputs = a.iter().zip(b).zip(c).zip(fa).zip(fb).zip(fc);
    for ((((((&a, &b), &c), &fa), &fb), &fc), (next, code)) in inputs.zip(next.iter_mut().zip(code))
    {
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        let x = if fa.abs() <= fb.abs() { a } else { b };
        if options.converged(lo, hi, x) {
            *code = TOLERANCE;
            continue;
        }
        if lo.next_up() == hi {
            *code = NO_PROGRESS;
            continue;
        }
        let mut t = T::HALF;
        let scale = mx(mx(fa.abs(), fb.abs()), fc.abs());
        let (ya, yb, yc) = (fa / scale, fb / scale, fc / scale);
        let xi = (a - b) / (c - b);
        let phi = (ya - yb) / (yc - yb);
        if xi > T::ZERO && xi < T::ONE && phi > T::ONE - (T::ONE - xi).sqrt() && phi < xi.sqrt() {
            let candidate = ya / (ya - yb) * (yc / (yc - yb))
                + (c - a) / (b - a) * (ya / (ya - yc)) * (yb / (yb - yc));
            if candidate.is_finite() && candidate > T::ZERO && candidate < T::ONE {
                t = candidate;
            }
        }
        let margin = (options.tolerance(x) / (hi - lo)) * T::HALF;
        t = mn(mx(t, margin), T::ONE - margin);
        let mut point = if t == T::HALF {
            crate::float::midpoint(a, b)
        } else {
            a * (T::ONE - t) + b * t
        };
        if point <= lo {
            point = lo.next_up();
        } else if point >= hi {
            point = hi.next_down();
        }
        *code = CONTINUE;
        *next = point;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bisect(x: [f64; 4], o: &Options<f64>) -> (u8, f64) {
        let (mut next, mut code) = ([f64::NAN], [9_u8]);
        let s = x.each_ref().map(core::slice::from_ref);
        bisect_propose(s, o, &mut next, &mut code);
        (code[0], next[0])
    }

    fn chandrupatla(x: [f64; 6]) -> (u8, f64) {
        let (mut next, mut code) = ([f64::NAN], [9_u8]);
        let o = Options::<f64>::default();
        let s = x.each_ref().map(core::slice::from_ref);
        chandrupatla_propose(s, &o, &mut next, &mut code);
        (code[0], next[0])
    }

    #[test]
    fn bisect_tolerance_uses_the_end_with_the_smaller_or_equal_residual() {
        // Given xtol 0 and rtol 2 on [0, 1], the tolerance is 0 at the end 0 and 2 at the end 1.
        let o = Options::<f64> {
            xtol: 0.0,
            rtol: 2.0,
            ..Options::default()
        };
        // When the residuals are equal or smaller at the low end, then the low end decides.
        assert_eq!(bisect([0.0, 1.0, -1.0, 1.0], &o), (CONTINUE, 0.5));
        assert_eq!(bisect([0.0, 1.0, -1.0, 2.0], &o), (CONTINUE, 0.5));
        // When the high end has the smaller residual, then it decides and the lane has converged.
        assert_eq!(bisect([0.0, 1.0, -2.0, 1.0], &o).0, TOLERANCE);
    }

    #[test]
    fn chandrupatla_interpolation_bounds_are_strict_at_exact_values() {
        // Given ordinates 1/4, -1/2, 1 (scale 1) the ratio phi is exactly 1/2.
        // When xi = 1/4, phi equals sqrt(xi): no interpolation, so the proposal is the midpoint.
        assert_eq!(
            chandrupatla([1.0, 0.0, 4.0, 0.25, -0.5, 1.0]),
            (CONTINUE, 0.5)
        );
        // When xi = 3/4, phi equals 1 - sqrt(1 - xi): again the midpoint.
        assert_eq!(
            chandrupatla([3.0, 0.0, 4.0, 0.25, -0.5, 1.0]),
            (CONTINUE, 1.5)
        );
    }
}
