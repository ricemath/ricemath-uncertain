//! The private generator shared by `monte_carlo` and the Bayesian line fit.
//!
//! `xoshiro256**` seeded by `SplitMix64`, with Box-Muller normals (a spare value is kept).

/// Correctly rounded `u64` to `f64`, the same bits as an `as` cast: the high half is exact
/// and the final addition is the only rounding.
pub(crate) fn u64_to_f64(value: u64) -> f64 {
    let high = u32::try_from(value >> 32).unwrap_or(u32::MAX);
    let low = u32::try_from(value & 0xFFFF_FFFF).unwrap_or(u32::MAX);
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}

/// xoshiro256** generator state, seeded by splitmix64.
pub(crate) struct Rng {
    pub(crate) s: [u64; 4],
    pub(crate) spare: Option<f64>,
}

impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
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

    pub(crate) fn next_u64(&mut self) -> u64 {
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
    pub(crate) fn uniform(&mut self) -> f64 {
        u64_to_f64((self.next_u64() >> 11) + 1) / u64_to_f64(1u64 << 53)
    }

    pub(crate) fn normal(&mut self) -> f64 {
        if let Some(z) = self.spare.take() {
            return z;
        }
        let (z0, z1) = crate::math::box_muller(self.uniform(), self.uniform());
        self.spare = Some(z1);
        z0
    }
}
