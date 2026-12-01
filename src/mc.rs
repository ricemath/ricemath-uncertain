//! Monte Carlo propagation of distributions (JCGM 101) to check the linear result.
//! See `docs/monte-carlo.md`.
use alloc::{vec, vec::Vec};

use crate::uncertain::{Uncertain, cholesky, covariance_matrix};

/// Summary of a Monte Carlo propagation of one output quantity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct McResult {
    /// Number of output samples.
    pub samples: usize,
    /// Sample mean of the output.
    pub mean: f64,
    /// Sample standard deviation of the output (divisor `samples - 1`).
    pub std_dev: f64,
    /// The 2.5 % quantile of the output (sorted sample of rank `ceil(0.025 * samples)`).
    pub low: f64,
    /// The 97.5 % quantile of the output (sorted sample of rank `ceil(0.975 * samples)`).
    pub high: f64,
}

impl McResult {
    /// Returns whether the linear standard deviation of `linear` agrees with the
    /// Monte Carlo standard deviation: `|linear - mc| <= rel_tol * mc`.
    /// A NaN on either side gives `false`.
    #[must_use]
    pub fn agrees_with(&self, linear: &Uncertain, rel_tol: f64) -> bool {
        (linear.std_dev() - self.std_dev).abs() <= rel_tol * self.std_dev
    }
}

/// Propagates `inputs` through `f` with `samples` Monte Carlo draws.
///
/// The inputs are drawn as a multivariate normal with their nominal values as
/// mean and their covariance matrix, through its Cholesky factor. The generator
/// is xoshiro256** seeded by splitmix64 from `seed`, with Box-Muller normals
/// through `libm`: the same `seed` gives bit-identical results on every platform.
/// If the covariance matrix cannot be factored (for example a NaN or infinite
/// standard deviation) or `samples` is zero, all fields except `samples` are NaN.
pub fn monte_carlo(
    inputs: &[Uncertain],
    f: impl Fn(&[f64]) -> f64,
    samples: usize,
    seed: u64,
) -> McResult {
    let mut result = McResult {
        samples,
        mean: f64::NAN,
        std_dev: f64::NAN,
        low: f64::NAN,
        high: f64::NAN,
    };
    let Ok(lower) = cholesky(&covariance_matrix(inputs)) else {
        return result;
    };
    if samples == 0 {
        return result;
    }
    let mut rng = Rng::new(seed);
    let (mut z, mut x) = (vec![0.0; inputs.len()], vec![0.0; inputs.len()]);
    let mut ys = Vec::with_capacity(samples);
    for _ in 0..samples {
        z.iter_mut().for_each(|zi| *zi = rng.normal());
        for (i, xi) in x.iter_mut().enumerate() {
            let offset: f64 = lower[i][..=i].iter().zip(&z).map(|(l, z)| l * z).sum();
            *xi = inputs[i].nominal() + offset;
        }
        ys.push(f(&x));
    }
    let m = samples as f64;
    result.mean = ys.iter().sum::<f64>() / m;
    let squares: f64 = ys
        .iter()
        .map(|y| (y - result.mean) * (y - result.mean))
        .sum();
    result.std_dev = crate::math::sqrt(squares / (m - 1.0));
    ys.sort_unstable_by(f64::total_cmp);
    result.low = ys[rank(samples, 25)];
    result.high = ys[rank(samples, 975)];
    result
}

/// Zero-based index of the sample of rank `ceil(per_mille / 1000 * samples)`.
fn rank(samples: usize, per_mille: u128) -> usize {
    let rank = (samples as u128 * per_mille).div_ceil(1000);
    (rank as usize).clamp(1, samples) - 1
}

/// xoshiro256** generator state, seeded by splitmix64.
struct Rng {
    s: [u64; 4],
    spare: Option<f64>,
}

impl Rng {
    fn new(seed: u64) -> Self {
        let mut state = seed;
        let mut splitmix64 = || {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        Self {
            s: [splitmix64(), splitmix64(), splitmix64(), splitmix64()],
            spare: None,
        }
    }

    fn next_u64(&mut self) -> u64 {
        let s = &mut self.s;
        let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    }

    /// Uniform in (0, 1], so the logarithm of Box-Muller is finite.
    fn uniform(&mut self) -> f64 {
        ((self.next_u64() >> 11) + 1) as f64 / (1u64 << 53) as f64
    }

    fn normal(&mut self) -> f64 {
        if let Some(z) = self.spare.take() {
            return z;
        }
        let (z0, z1) = crate::math::box_muller(self.uniform(), self.uniform());
        self.spare = Some(z1);
        z0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::Cell;

    // Pins of the present stream, captured once from the real code, not reference
    // values or an independent validation route. Exact cases below are separate.
    #[test]
    fn present_stream_bits() {
        {
            let seed = 0u64;
            let expected = [
                11091344671253066420,
                13793997310169335082,
                1900383378846508768,
                7684712102626143532,
                13521403990117723737,
                18442103541295991498,
                7788427924976520344,
                9881088229871127103,
                15781505947799885617,
                16949938600482740797,
                2108416074180405844,
                1240209487116192693,
                1967799970308132508,
                12079539854699322239,
                9150657576430337180,
                5466973851375020728,
            ];
            let mut rng = Rng::new(seed);
            for bits in expected {
                assert_eq!(rng.next_u64(), bits);
            }
            let expected = [
                4603590915185536703,
                4604910569794382537,
                4592087793236784104,
                4601176221580626764,
                4604777467587326086,
                4607180152915049850,
                4601277506563390804,
                4602999969657518178,
                4605881032996350579,
                4606451556752543380,
                4592900420952932144,
                4589508988972212560,
                4592351139297181072,
                4604073432364953820,
                4602607808957388672,
                4599010461569639340,
            ];
            let mut rng = Rng::new(seed);
            for bits in expected {
                assert_eq!(rng.uniform().to_bits(), bits);
            }
            let expected = [
                13802657673666815597,
                13830593125689239460,
                13834364028456534678,
                4607483836652131596,
                4605274506300880118,
                13786760163545930231,
                13831817200252420693,
                13822299119393139398,
                4602455650286010621,
                13821955122037873919,
                4611234209089093534,
                4605866358390733881,
                13831414648047989853,
                13833925667375111709,
                13823170334330753187,
                4607786895894984924,
            ];
            let mut rng = Rng::new(seed);
            for bits in expected {
                assert_eq!(rng.normal().to_bits(), bits);
            }
            // The eight pairs also pin Box-Muller independently of spare reuse.
            let mut rng = Rng::new(seed);
            for pair in expected.chunks_exact(2) {
                let (a, b) = crate::math::box_muller(rng.uniform(), rng.uniform());
                assert_eq!([a.to_bits(), b.to_bits()], [pair[0], pair[1]]);
            }
            let r = monte_carlo(
                &[Uncertain::new(3.0, 2.0).unwrap()],
                |v| 2.0 * v[0] - 1.0,
                16,
                seed,
            );
            assert_eq!(r.samples, 16);
            assert_eq!(
                [r.mean, r.std_dev, r.low, r.high].map(f64::to_bits),
                [
                    4616819066177229073,
                    4616652582634672326,
                    13835921801444590892,
                    4623282062780088271
                ],
            );
        }
        {
            let seed = 18446744073709551615u64;
            let expected = [
                10328197420357168392,
                14156678507024973869,
                9357971779955476126,
                13791585006304312367,
                10463432026814718762,
                13498236496097551653,
                6831296623176769502,
                14161350843019729634,
                11558284878126271842,
                11331410254202166410,
                4742038592102647401,
                809304973552138745,
                8839074049581579390,
                8873532491084022193,
                3525529801700352095,
                14324370401275619504,
            ];
            let mut rng = Rng::new(seed);
            for bits in expected {
                assert_eq!(rng.next_u64(), bits);
            }
            let expected = [
                4603218284691935190,
                4605087660222534705,
                4602744541703457801,
                4604909391911635944,
                4603284317214619541,
                4604766155334386549,
                4600342808026476984,
                4605089941636594644,
                4603818913333424010,
                4603708134708461068,
                4598302516980506162,
                4586483516141670528,
                4602303528169450432,
                4602337178991230162,
                4596053820684481428,
                4605169541030274278,
            ];
            let mut rng = Rng::new(seed);
            for bits in expected {
                assert_eq!(rng.uniform().to_bits(), bits);
            }
            let expected = [
                4593149332853897200,
                13830872347484064271,
                13804001417468120359,
                13831297155321305521,
                13816820485777949732,
                13830815192814739047,
                4594800429599691720,
                13832359605799594877,
                13828106379849456843,
                13827277155348923865,
                4609821776324113347,
                4601753456843590725,
                13831475062954817827,
                4594363404106150380,
                4599108488990621161,
                13834130553414772799,
            ];
            let mut rng = Rng::new(seed);
            for bits in expected {
                assert_eq!(rng.normal().to_bits(), bits);
            }
            // The eight pairs also pin Box-Muller independently of spare reuse.
            let mut rng = Rng::new(seed);
            for pair in expected.chunks_exact(2) {
                let (a, b) = crate::math::box_muller(rng.uniform(), rng.uniform());
                assert_eq!([a.to_bits(), b.to_bits()], [pair[0], pair[1]]);
            }
            let r = monte_carlo(
                &[Uncertain::new(3.0, 2.0).unwrap()],
                |v| 2.0 * v[0] - 1.0,
                16,
                seed,
            );
            assert_eq!(r.samples, 16);
            assert_eq!(
                [r.mean, r.std_dev, r.low, r.high].map(f64::to_bits),
                [
                    4614815221646676151,
                    4615061456412364048,
                    13835454851361067134,
                    4622575846397598178
                ],
            );
        }
    }

    #[test]
    fn agreement_at_and_around_exact_boundary() {
        let mc = McResult {
            samples: 3,
            mean: 0.0,
            std_dev: 2.0,
            low: -2.0,
            high: 2.0,
        };
        // Exact arithmetic: |1 - 2| = |3 - 2| = 0.5 * 2 = 1.
        let below = f64::from_bits(0.5f64.to_bits() - 1);
        for sd in [1.0, 3.0] {
            let linear = Uncertain::new(0.0, sd).unwrap();
            assert!(mc.agrees_with(&linear, 0.5));
            assert!(!mc.agrees_with(&linear, below));
        }
        let same = Uncertain::new(0.0, 2.0).unwrap();
        assert!(mc.agrees_with(&same, 0.0));
        assert!(!mc.agrees_with(&same, -0.5));
        assert!(!mc.agrees_with(&same, f64::NAN));
        let zero = McResult { std_dev: 0.0, ..mc };
        assert!(zero.agrees_with(&Uncertain::new(0.0, 0.0).unwrap(), 0.0));
        assert!(!zero.agrees_with(&same, 0.5));
        let nan = McResult {
            std_dev: f64::NAN,
            ..mc
        };
        assert!(!nan.agrees_with(&same, 0.5));
        let undefined = Uncertain::sqrt(&Uncertain::new(0.0, 1.0).unwrap());
        assert!(!mc.agrees_with(&undefined, 0.5));
    }

    #[test]
    fn exact_sample_summary_and_evaluation_count() {
        let calls = Cell::new(0);
        // The callback supplies {-1, 1, 3}: mean 1, sample variance 4.
        let r = monte_carlo(
            &[],
            |_| {
                let i = calls.get();
                calls.set(i + 1);
                [-1.0, 1.0, 3.0][i]
            },
            3,
            0,
        );
        assert_eq!(calls.get(), 3);
        assert_eq!(
            r,
            McResult {
                samples: 3,
                mean: 1.0,
                std_dev: 2.0,
                low: -1.0,
                high: 3.0
            }
        );
        // A zero-uncertainty linear input is an exact degenerate distribution.
        let r = monte_carlo(
            &[Uncertain::new(3.0, 0.0).unwrap()],
            |v| 2.0 * v[0] - 1.0,
            3,
            0,
        );
        assert_eq!(
            r,
            McResult {
                samples: 3,
                mean: 5.0,
                std_dev: 0.0,
                low: 5.0,
                high: 5.0
            }
        );
    }

    #[test]
    fn invalid_and_single_sample_boundaries() {
        let calls = Cell::new(0);
        let f = |_: &[f64]| {
            calls.set(calls.get() + 1);
            7.0
        };
        let infinite = Uncertain::new(0.0, f64::INFINITY).unwrap();
        for (inputs, samples) in [(&[][..], 0), (core::slice::from_ref(&infinite), 3)] {
            let r = monte_carlo(inputs, f, samples, 0);
            assert_eq!(r.samples, samples);
            assert!(
                [r.mean, r.std_dev, r.low, r.high]
                    .iter()
                    .all(|x| x.is_nan())
            );
            assert_eq!(calls.get(), 0);
        }
        let r = monte_carlo(&[], f, 1, 0);
        assert_eq!(calls.get(), 1);
        assert_eq!((r.samples, r.mean, r.low, r.high), (1, 7.0, 7.0, 7.0));
        assert!(r.std_dev.is_nan());
    }

    #[test]
    fn nearest_rank_boundaries_and_sorted_output() {
        // Hand-counted nearest ranks for 2.5% and 97.5%, including exact
        // integer ranks at 40, 80 and 1000 samples, and the adjacent counts.
        for (n, lo, hi) in [
            (1, 0, 0),
            (2, 0, 1),
            (39, 0, 38),
            (40, 0, 38),
            (41, 1, 39),
            (79, 1, 77),
            (80, 1, 77),
            (81, 2, 78),
            (1000, 24, 974),
        ] {
            assert_eq!(rank(n, 25), lo);
            assert_eq!(rank(n, 975), hi);
            let calls = Cell::new(0);
            let r = monte_carlo(
                &[],
                |_| {
                    let i = calls.get();
                    calls.set(i + 1);
                    (n - i - 1) as f64
                },
                n,
                0,
            );
            assert_eq!(calls.get(), n);
            assert_eq!((r.low, r.high), (lo as f64, hi as f64));
        }
    }

    #[test]
    fn shared_input_cancels_for_every_draw() {
        let x = Uncertain::new(3.0, 2.0).unwrap();
        let calls = Cell::new(0);
        let r = monte_carlo(
            &[x.clone(), x],
            |v| {
                calls.set(calls.get() + 1);
                assert_eq!(v[0].to_bits(), v[1].to_bits());
                v[1] - v[0]
            },
            17,
            7,
        );
        assert_eq!(calls.get(), 17);
        assert_eq!(
            r,
            McResult {
                samples: 17,
                mean: 0.0,
                std_dev: 0.0,
                low: 0.0,
                high: 0.0
            }
        );
    }
}
