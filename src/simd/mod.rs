//! Vector lane kernels with run-time dispatch. The scalar kernels of `batch::kernel` are the
//! bit-exact reference; the vector kernels give the same bits.
use crate::batch::kernel::{self, Lane, Op};

#[cfg(target_arch = "x86_64")]
mod x86_64;

/// True when the AVX2 kernels run.
#[cfg(target_arch = "x86_64")]
fn avx2() -> bool {
    #[cfg(feature = "std")]
    {
        use std::sync::OnceLock;
        static USE: OnceLock<bool> = OnceLock::new();
        *USE.get_or_init(|| {
            let forced =
                std::env::var("RICEMATH_UNCERTAIN_BATCH_KERNEL").is_ok_and(|v| v == "scalar");
            !forced && std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma")
        })
    }
    #[cfg(not(feature = "std"))]
    {
        cfg!(target_feature = "avx2")
    }
}

/// Name of the kernel in use.
pub(crate) fn kernel_name() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    if avx2() {
        return "x86-64-v3 avx2";
    }
    "scalar"
}

macro_rules! dispatch {
    ($(($t:ty, $nf:ident, $cb:ident, $cs:ident))+) => {$(
        /// [`kernel::nominal_and_factors`] for the type, vectorised when possible.
        pub(crate) fn $nf(
            op: Op,
            a_nom: &[$t],
            b_nom: &[$t],
            nom: &mut [$t],
            left: &mut [$t],
            right: &mut [$t],
        ) {
            #[cfg(target_arch = "x86_64")]
            if avx2() {
                // SAFETY: `avx2()` is true, so the CPU has AVX2 (or it is a build target feature).
                return unsafe { x86_64::$nf(op, a_nom, b_nom, nom, left, right) };
            }
            kernel::nominal_and_factors(op, a_nom, b_nom, nom, left, right);
        }

        /// [`kernel::combine`] for the type, vectorised when possible.
        pub(crate) fn $cb(lane: &Lane<'_, $t>, out_d: &mut [$t], out_s: &mut [$t]) {
            #[cfg(target_arch = "x86_64")]
            if avx2() {
                // SAFETY: `avx2()` is true, so the CPU has AVX2 (or it is a build target feature).
                return unsafe { x86_64::$cb(lane, out_d, out_s) };
            }
            kernel::combine(lane, out_d, out_s);
        }

        /// [`kernel::covariance_step`] for the type, vectorised when possible.
        pub(crate) fn $cs(da: &[$t], db: &[$t], ia: &[$t], ib: &[$t], sum: &mut [$t]) {
            #[cfg(target_arch = "x86_64")]
            if avx2() {
                // SAFETY: `avx2()` is true, so the CPU has AVX2 (or it is a build target feature).
                return unsafe { x86_64::$cs(da, db, ia, ib, sum) };
            }
            kernel::covariance_step(da, db, ia, ib, sum);
        }
    )+};
}
dispatch! {
    (f64, nominal_and_factors_f64, combine_f64, covariance_step_f64)
    (f32, nominal_and_factors_f32, combine_f32, covariance_step_f32)
}
