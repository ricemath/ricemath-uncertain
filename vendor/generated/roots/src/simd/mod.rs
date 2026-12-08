//! Runtime selection of proposal kernels; scalar kernels define the arithmetic.
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;
use crate::{Options, batch::kernel};
fn enabled() -> bool {
    #[cfg(all(
        any(
            target_arch = "x86_64",
            all(target_arch = "aarch64", target_feature = "neon")
        ),
        feature = "std"
    ))]
    {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ENABLED.get_or_init(|| {
            #[cfg(target_arch = "x86_64")]
            let supported =
                std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
            #[cfg(target_arch = "aarch64")]
            let supported = true;
            std::env::var("RICEMATH_ROOTS_BATCH_KERNEL").as_deref() != Ok("scalar") && supported
        })
    }
    #[cfg(not(all(
        any(
            target_arch = "x86_64",
            all(target_arch = "aarch64", target_feature = "neon")
        ),
        feature = "std"
    )))]
    {
        cfg!(all(target_arch = "x86_64", target_feature = "avx2"))
    }
}
pub(crate) fn kernel_name() -> &'static str {
    if enabled() {
        if cfg!(target_arch = "aarch64") {
            "aarch64 neon"
        } else {
            "x86-64-v3 avx2"
        }
    } else {
        "scalar"
    }
}
macro_rules! dispatch {
    ($name:ident, $t:ty, $n:literal, $scalar:ident, $vector:ident, $interp:literal, $pattern:pat => $mapped:expr) => {
        pub(crate) fn $name(input: [&[$t]; $n], o: &Options<$t>, next: &mut [$t], code: &mut [u8]) {
            #[cfg(target_arch = "x86_64")]
            if enabled() {
                let $pattern = input;
                let mapped = $mapped;
                // SAFETY: runtime detection or target configuration guarantees AVX2.
                unsafe { x86_64::$vector::<$interp>(mapped, o, next, code) };
                return;
            }
            #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
            if enabled() {
                let $pattern = input;
                let mapped = $mapped;
                // SAFETY: this module is compiled only with NEON enabled.
                unsafe { aarch64::$vector::<$interp>(mapped, o, next, code) };
                return;
            }
            kernel::$scalar(input, o, next, code);
        }
    };
}
dispatch!(bisect_propose_f64, f64, 4, bisect_propose, propose_f64, false, [a,b,fa,fb] => [a,b,a,fa,fb,fa]);
dispatch!(bisect_propose_f32, f32, 4, bisect_propose, propose_f32, false, [a,b,fa,fb] => [a,b,a,fa,fb,fa]);
dispatch!(chandrupatla_propose_f64, f64, 6, chandrupatla_propose, propose_f64, true, x => x);
dispatch!(chandrupatla_propose_f32, f32, 6, chandrupatla_propose, propose_f32, true, x => x);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chandrupatla_f32_distinct_nan_payloads() {
        // Given lane 1 from random_f32, n=8, iteration=5640, with two distinct NaNs.
        let row = [
            0x7ff4_dbc9,
            0x7fbd_a363,
            0x66ee_d2b2,
            0xf086_d2e4,
            0xb590_1887,
            0x60cc_153c,
        ];
        let state = row.map(|bits| [f32::from_bits(bits); 9]);
        let options = Options {
            xtol: 0.0,
            rtol: 0.0,
            ..Options::default()
        };
        // When dispatched proposals include full vectors and a scalar tail.
        for n in [1, 4, 8, 9] {
            let input = state.each_ref().map(|s| &s[..n]);
            let (mut got, mut want) = ([13.0; 9], [13.0; 9]);
            let (mut gc, mut wc) = ([255; 9], [255; 9]);
            chandrupatla_propose_f32(input, &options, &mut got[..n], &mut gc[..n]);
            kernel::chandrupatla_propose(input, &options, &mut want[..n], &mut wc[..n]);
            // Then every active proposal is NaN, codes match, and unused output stays intact.
            assert!(got[..n].iter().all(|x| x.is_nan()));
            assert!(want[..n].iter().all(|x| x.is_nan()));
            assert_eq!(gc, wc);
            let bits = |x: f32| {
                if x.is_nan() {
                    f32::NAN.to_bits()
                } else {
                    x.to_bits()
                }
            };
            assert_eq!(got.map(bits), want.map(bits));
            assert_eq!(got[n..], [13.0; 9][n..]);
        }
    }
}
