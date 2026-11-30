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

    #[test]
    fn capture_present_stream() {
        for seed in [0, u64::MAX] {
            let mut rng = Rng::new(seed);
            std::println!("SEED {seed}");
            std::println!("U64 {:?}", (0..16).map(|_| rng.next_u64()).collect::<Vec<_>>());
            let mut rng = Rng::new(seed);
            std::println!("UNIFORM {:?}", (0..16).map(|_| rng.uniform().to_bits()).collect::<Vec<_>>());
            let mut rng = Rng::new(seed);
            std::println!("NORMAL {:?}", (0..16).map(|_| rng.normal().to_bits()).collect::<Vec<_>>());
            let r = monte_carlo(&[Uncertain::new(3.0, 2.0).unwrap()], |v| 2.0 * v[0] - 1.0, 16, seed);
            std::println!("MC {:?}", [r.mean, r.std_dev, r.low, r.high].map(f64::to_bits));
        }
    }
}
