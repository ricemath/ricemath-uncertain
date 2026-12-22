//! Seeded propagation laws, checked against algebraic identities and analytic formulas.
#![cfg(feature = "alloc")]

use ricemath_uncertain::{
    Uncertain, UncertainN, correlated_values, correlation, covariance, covariance_matrix, erf, erfc,
};

const CASES: usize = 2000;
// Source: docs/validation-report.json, route o entries, tolerance; read = direct.
const TOL64: f64 = 1e-13;
// Source: docs/f32.md, f32 replay rule item 3, F = 256; read = direct.
const TOL32: f64 = 256.0 * f32::EPSILON as f64; // 0.000030517578125
// Source: docs/core-spec.md, analytic comparisons absolute floor; read = direct.
const TINY: f64 = 1e-12;
// Source: docs/core-spec.md, covariance round-trip matrix-relative bound; read = direct.
const MATRIX_TOL: f64 = 1e-12;

/// Exact conversion of an integer below 2^53 to `f64`, so the value is the same as an `as` cast.
fn exact_f64(x: u64) -> f64 {
    f64::from(u32::try_from(x >> 32).unwrap()) * 4_294_967_296.0
        + f64::from(u32::try_from(x & 0xffff_ffff).unwrap())
}

struct Rng(u64);
impl Rng {
    fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let bits = self.0.wrapping_mul(0x2545_f491_4f6c_dd1d);
        lo + (hi - lo) * (exact_f64(bits >> 11) / 9_007_199_254_740_992.0)
    }
    fn deviation(&mut self, case: usize) -> f64 {
        match case % 31 {
            0 => 0.0,
            1 => 1.0,
            _ => self.uniform(0.0, 1.0),
        }
    }
    fn input(&mut self, case: usize) -> Uncertain {
        Uncertain::new(self.uniform(-10.0, 10.0), self.deviation(case)).unwrap()
    }
}

fn cases(seed: u64, mut property: impl FnMut(&mut Rng, usize)) {
    let mut rng = Rng(seed);
    let mut count = 0;
    for case in 0..CASES {
        let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
            property(&mut rng, case);
        }));
        assert!(result.is_ok(), "seed={seed:#018x}, case={case}");
        count += 1;
    }
    assert!(count >= 2000, "seed={seed:#018x}, cases={count}");
}

fn close(a: f64, b: f64, tol: f64, tiny: f64) {
    assert!(
        (a - b).abs() <= tol * a.abs().max(b.abs()) + tiny,
        "actual={a:e}, expected={b:e}, tol={tol:e}, tiny={tiny:e}"
    );
}

// self_difference_is_exact: the same input has derivative 1 - 1 = 0.
#[test]
fn self_difference_is_exact() {
    const SEED: u64 = 0x13b7_c492_08af_6de1;
    cases(SEED, |rng, case| {
        let x = rng.input(case);
        let zero = &x - &x;
        assert_eq!(zero.nominal(), 0.0);
        assert_eq!(zero.std_dev(), 0.0);
    });
}

// sum_of_equal_inputs: fully correlated derivatives add, giving 2 sigma.
#[test]
fn sum_of_equal_inputs() {
    const SEED: u64 = 0x2d05_a814_b67c_903f;
    cases(SEED, |rng, case| {
        let x = rng.input(case);
        close((&x + &x).std_dev(), 2.0 * x.std_dev(), TOL64, TINY);
    });
}

// independent_product: independent input variances add with squared partials.
#[test]
fn independent_product() {
    const SEED: u64 = 0x39ec_126a_f840_57bd;
    cases(SEED, |rng, case| {
        let a = rng.input(case);
        let b = rng.input(case + 1);
        let expected = (b.nominal() * a.std_dev()).powi(2) + (a.nominal() * b.std_dev()).powi(2);
        close((&a * &b).std_dev().powi(2), expected, TOL64, TINY);
    });
}

// scaling: an exact multiplier scales every derivative; negation changes only sign.
#[test]
fn scaling() {
    const SEED: u64 = 0x461a_907e_d25b_c83f;
    cases(SEED, |rng, case| {
        let x = rng.input(case);
        let c = if case % 31 == 0 {
            0.0
        } else {
            rng.uniform(-10.0, 10.0)
        };
        close(
            (&x * Uncertain::exact(c)).std_dev(),
            c.abs() * x.std_dev(),
            TOL64,
            TINY,
        );
        close((-&x).std_dev(), x.std_dev(), TOL64, TINY);
    });
}

// Inverse pairs have total derivative 1. Factors allow chain rounding: 4 for
// exp/ln, sqrt/square, sinh/asinh; 16 near asin's edge (1/cos(1.5) < 15);
// 128 for tanh/atanh (cosh(3)^2 < 102). Inputs stay on the inverse branches.
// TINY is the f64 absolute floor; f32 uses TOL32 at zero (s = 1 in its rule).
macro_rules! inverse_checks {
    ($rng:expr, $case:expr, $make:expr, $tol:expr, $tiny:expr) => {{
        let make = $make;
        let sigma = $rng.deviation($case);
        let inputs = [
            $rng.uniform(-10.0, 10.0),
            $rng.uniform(0.100_001, 10.0),
            $rng.uniform(-1.499_999, 1.499_999),
            $rng.uniform(-2.999_999, 2.999_999),
            $rng.uniform(-10.0, 10.0),
        ];
        for (kind, nominal) in inputs.into_iter().enumerate() {
            let x = make(nominal, sigma);
            let (y, factor) = match kind {
                0 => (x.exp().ln(), 4.0),
                1 => (x.sqrt().powi(2), 4.0),
                2 => (x.sin().asin(), 16.0),
                3 => (x.tanh().atanh(), 128.0),
                _ => (x.sinh().asinh(), 4.0),
            };
            close(
                f64::from(y.nominal()),
                f64::from(x.nominal()),
                $tol * factor,
                $tiny,
            );
            close(
                f64::from(y.std_dev()),
                f64::from(x.std_dev()),
                $tol * factor,
                $tiny,
            );
        }
    }};
}

// inverse_round_trips: the inverse functions cancel in value and by the chain rule.
#[test]
fn inverse_round_trips() {
    const SEED: u64 = 0x571f_b430_9c28_6ade;
    cases(SEED, |rng, case| {
        inverse_checks!(rng, case, |n, s| Uncertain::new(n, s).unwrap(), TOL64, TINY);
    });
}

// pythagorean_identity: sin^2 + cos^2 = 1, with derivative 2sin cos - 2cos sin = 0.
#[test]
fn pythagorean_identity() {
    const SEED: u64 = 0x681c_ef93_a047_d25b;
    cases(SEED, |rng, case| {
        let x = rng.input(case);
        let y = x.sin() * x.sin() + x.cos() * x.cos();
        close(y.nominal(), 1.0, TOL64, TINY);
        assert!(y.std_dev() <= TINY, "std_dev={:e}", y.std_dev());
    });
}

// covariance_symmetry_and_self: covariance is a symmetric inner product;
// its diagonal is variance and Cauchy-Schwarz bounds normalized correlation.
#[test]
fn covariance_symmetry_and_self() {
    const SEED: u64 = 0x79d2_154f_ba60_8ce3;
    cases(SEED, |rng, case| {
        let x = rng.input(case);
        let y = rng.input(case + 1);
        let a = &x * Uncertain::exact(rng.uniform(-10.0, 10.0)) + &y;
        let b = &y * Uncertain::exact(rng.uniform(-10.0, 10.0)) - &x;
        assert_eq!(covariance(&a, &b), covariance(&b, &a));
        assert_eq!(covariance(&x, &x), x.variance());
        if x.std_dev() > 0.0 {
            close(correlation(&x, &x), 1.0, TOL64, TINY);
        }
        assert!(correlation(&a, &b).abs() <= 1.0 + TOL64);
    });
}

// correlated_round_trip: positive diagonal L makes C = L L^T positive definite;
// reconstructing inputs must preserve every covariance, including small entries.
#[test]
fn correlated_round_trip() {
    const SEED: u64 = 0x8ae4_3b71_06df_952c;
    cases(SEED, |rng, _| {
        let mut lower = [[0.0; 3]; 3];
        for (i, row) in lower.iter_mut().enumerate() {
            for (j, entry) in row.iter_mut().enumerate().take(i + 1) {
                *entry = if i == j {
                    rng.uniform(0.1, 1.0)
                } else {
                    rng.uniform(-1.0, 1.0)
                };
            }
        }
        let cov: Vec<Vec<f64>> = lower
            .iter()
            .map(|a| {
                lower
                    .iter()
                    .map(|b| a.iter().zip(b).map(|(x, y)| x * y).sum())
                    .collect()
            })
            .collect();
        let scale = cov.iter().flatten().fold(0.0_f64, |s, c| s.max(c.abs()));
        let nominals = core::array::from_fn::<_, 3, _>(|_| rng.uniform(-10.0, 10.0));
        let values = correlated_values(&nominals, &cov).unwrap();
        let actual = covariance_matrix(&values);
        for (a, b) in actual.iter().flatten().zip(cov.iter().flatten()) {
            close(*a, *b, 0.0, MATRIX_TOL * scale);
        }
    });
}

// erf_erfc_sum: complementary error functions sum to 1 and have opposite derivatives.
#[test]
fn erf_erfc_sum() {
    const SEED: u64 = 0x9b36_dca0_5e81_247f;
    cases(SEED, |rng, case| {
        let x = rng.input(case);
        let y = erf(&x) + erfc(&x);
        close(y.nominal(), 1.0, TOL64, TINY);
        assert!(y.std_dev() <= TINY, "std_dev={:e}", y.std_dev());
    });
}

/// Round-to-nearest-even `f64` to `f32`, the same bits as an `as` cast, made from the
/// bit patterns so that no lossy cast is needed.
fn narrow(value: f64) -> f32 {
    let bits = value.to_bits();
    let sign = u32::try_from(bits >> 63).unwrap_or(0) << 31;
    let exp = (bits >> 52) & 0x7FF;
    let mant = bits & ((1u64 << 52) - 1);
    let round = |m: u64, shift: u32| -> u64 {
        let (q, rem, half) = (m >> shift, m & ((1u64 << shift) - 1), 1u64 << (shift - 1));
        q + u64::from(rem > half || (rem == half && q & 1 == 1))
    };
    let magnitude: u64 = if exp == 0x7FF {
        if mant == 0 {
            0x7F80_0000
        } else {
            0x7FC0_0000 | (mant >> 29)
        }
    } else if exp >= 1151 {
        0x7F80_0000
    } else if exp >= 897 {
        let q = round(mant | (1u64 << 52), 29);
        (((exp - 896) << 23) + q - (1u64 << 23)).min(0x7F80_0000)
    } else if exp == 0 || exp < 873 {
        0
    } else {
        let shift = u32::try_from(926 - exp).unwrap_or(63);
        round(mant | (1u64 << 52), shift)
    };
    f32::from_bits(sign | u32::try_from(magnitude).unwrap_or(0x7F80_0000))
}

macro_rules! fixed_properties {
    ($module:ident, $ty:ty, $convert:expr, $tol:expr, $tiny:expr, $seeds:expr) => {
        mod $module {
            use super::*;
            type Fixed = UncertainN<$ty, 2>;
            fn convert(value: f64) -> $ty {
                ($convert)(value)
            }
            const SEEDS: [u64; 3] = $seeds;

            // self_difference_is_exact: identical dense derivative arrays cancel exactly.
            #[test]
            fn self_difference_is_exact() {
                cases(SEEDS[0], |rng, case| {
                    let x = Fixed::input(
                        case % 2,
                        convert(rng.uniform(-10.0, 10.0)),
                        convert(rng.deviation(case)),
                    )
                    .unwrap();
                    let zero = x - x;
                    assert_eq!(zero.nominal(), 0.0);
                    assert_eq!(zero.std_dev(), 0.0);
                });
            }

            // scaling: each dense derivative scales by c; negation preserves its norm.
            #[test]
            fn scaling() {
                cases(SEEDS[1], |rng, case| {
                    let x = Fixed::input(
                        case % 2,
                        convert(rng.uniform(-10.0, 10.0)),
                        convert(rng.deviation(case)),
                    )
                    .unwrap();
                    let c = if case % 31 == 0 {
                        0.0
                    } else {
                        convert(rng.uniform(-10.0, 10.0))
                    };
                    close(
                        f64::from((x * Fixed::exact(c)).std_dev()),
                        f64::from(c.abs()) * f64::from(x.std_dev()),
                        $tol,
                        $tiny,
                    );
                    close(
                        f64::from((-x).std_dev()),
                        f64::from(x.std_dev()),
                        $tol,
                        $tiny,
                    );
                });
            }

            // inverse_round_trips: inverse values and derivatives cancel for both scalar types.
            #[test]
            fn inverse_round_trips() {
                cases(SEEDS[2], |rng, case| {
                    inverse_checks!(
                        rng,
                        case,
                        |n, s| Fixed::input(case % 2, convert(n), convert(s)).unwrap(),
                        $tol,
                        $tiny
                    );
                });
            }
        }
    };
}
fixed_properties!(
    fixed_f64,
    f64,
    core::convert::identity,
    TOL64,
    TINY,
    [
        0xac42_781e_03b9_d65f,
        0xbd57_019a_e846_32cf,
        0xce60_a93b_725d_f418
    ]
);
fixed_properties!(
    fixed_f32,
    f32,
    narrow,
    TOL32,
    TOL32,
    [
        0xdf91_63c7_05ae_b842,
        0xe0a8_452d_b93f_761c,
        0xf1bc_9703_6d42_a85e
    ]
);

// matches_uncertain: dense and identity-indexed derivatives encode the same two inputs.
#[test]
fn matches_uncertain() {
    const SEED: u64 = 0x025d_a8b1_c764_39ef;
    cases(SEED, |rng, case| {
        let n = rng.uniform(0.100_001, 10.0);
        let m = rng.uniform(-10.0, 10.0);
        let s = rng.deviation(case);
        let t = rng.deviation(case + 1);
        let x = Uncertain::new(n, s).unwrap();
        let y = Uncertain::new(m, t).unwrap();
        let a = UncertainN::<f64, 2>::input(0, n, s).unwrap();
        let b = UncertainN::<f64, 2>::input(1, m, t).unwrap();
        for (fixed, allocated) in [
            (a + b, &x + &y),
            (a * b, &x * &y),
            (a.exp(), x.exp()),
            (a.ln(), x.ln()),
            (a.hypot(b), x.hypot(&y)),
            // Repeated shared inputs also exercise correlation across compositions.
            ((a + b) * a, (&x + &y) * &x),
        ] {
            close(fixed.nominal(), allocated.nominal(), TOL64, TINY);
            close(fixed.std_dev(), allocated.std_dev(), TOL64, TINY);
        }
    });
}
