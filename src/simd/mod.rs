//! Vector lane kernels with run-time dispatch. The scalar kernels of `batch::kernel` are the
//! bit-exact reference; the vector kernels give the same bits.
use crate::batch::kernel::{self, Lane, Op};

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod aarch64;

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
fn neon() -> bool {
    #[cfg(feature = "std")]
    {
        use std::sync::OnceLock;
        static USE: OnceLock<bool> = OnceLock::new();
        *USE.get_or_init(|| {
            !std::env::var("RICEMATH_UNCERTAIN_BATCH_KERNEL").is_ok_and(|v| v == "scalar")
        })
    }
    #[cfg(not(feature = "std"))]
    {
        false
    }
}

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
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    if neon() {
        return "aarch64 neon";
    }
    "scalar"
}

/// Batch lane steps per float type, vectorised when possible. Not nameable outside the crate.
pub trait Kernels: Sized {
    /// Lane step of [`kernel::nominal_and_factors`].
    fn batch_nominal_and_factors(
        op: Op,
        a_nom: &[Self],
        b_nom: &[Self],
        nom: &mut [Self],
        left: &mut [Self],
        right: &mut [Self],
    );
    /// Lane step of [`kernel::combine`].
    fn batch_combine(lane: &Lane<'_, Self>, out_d: &mut [Self], out_s: &mut [Self]);
    /// Lane step of [`kernel::covariance_step`].
    fn batch_covariance_step(da: &[Self], db: &[Self], ia: &[Self], ib: &[Self], sum: &mut [Self]);
}

macro_rules! dispatch {
    ($(($t:ty, $nf:ident, $cb:ident, $cs:ident, $x_cb:expr, $x_cs:expr))+) => {$(
        impl Kernels for $t {
            fn batch_nominal_and_factors(
                op: Op,
                a_nom: &[$t],
                b_nom: &[$t],
                nom: &mut [$t],
                left: &mut [$t],
                right: &mut [$t],
            ) {
                #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
                if neon() {
                    // SAFETY: this target enables NEON at compile time.
                    return unsafe { aarch64::$nf(op, a_nom, b_nom, nom, left, right) };
                }
                kernel::nominal_and_factors(op, a_nom, b_nom, nom, left, right);
            }

            fn batch_combine(lane: &Lane<'_, $t>, out_d: &mut [$t], out_s: &mut [$t]) {
                #[cfg(target_arch = "x86_64")]
                if $x_cb && avx2() {
                    // SAFETY: `avx2()` is true, so the CPU has AVX2 (or it is a build feature).
                    return unsafe { x86_64::$cb(lane, out_d, out_s) };
                }
                #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
                if neon() {
                    // SAFETY: this target enables NEON at compile time.
                    return unsafe { aarch64::$cb(lane, out_d, out_s) };
                }
                kernel::combine(lane, out_d, out_s);
            }

            fn batch_covariance_step(da: &[$t], db: &[$t], ia: &[$t], ib: &[$t], sum: &mut [$t]) {
                #[cfg(target_arch = "x86_64")]
                if $x_cs && avx2() {
                    // SAFETY: `avx2()` is true, so the CPU has AVX2 (or it is a build feature).
                    return unsafe { x86_64::$cs(da, db, ia, ib, sum) };
                }
                #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
                if neon() {
                    // SAFETY: this target enables NEON at compile time.
                    return unsafe { aarch64::$cs(da, db, ia, ib, sum) };
                }
                kernel::covariance_step(da, db, ia, ib, sum);
            }
        }
    )+};
}
// The last two flags say whether the AVX2 kernel of `combine` and of `covariance_step` is
// faster than the scalar kernel at 1000 lanes (docs/benchmarks.md). The AVX2 kernel of
// `nominal_and_factors` is never used: one operation per lane does not repay the vector
// code. The f64 kernels did not win either. A kernel that is not used stays only as a
// bit-exact test of the scalar kernel.
dispatch! {
    (f64, nominal_and_factors_f64, combine_f64, covariance_step_f64, false, false)
    (f32, nominal_and_factors_f32, combine_f32, covariance_step_f32, true, true)
}

#[cfg(all(
    test,
    feature = "std",
    any(
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_feature = "neon")
    )
))]
mod tests {
    use super::*;
    use std::process::Command;
    use std::string::String;

    /// The choice is cached once per process, so each value of the variable gets its own
    /// process: this test starts itself again with the kernel name that it expects.
    #[test]
    fn kernel_follows_the_environment() {
        #[cfg(target_arch = "x86_64")]
        let fast: fn() -> bool = avx2;
        #[cfg(target_arch = "x86_64")]
        let vector =
            if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") {
                "x86-64-v3 avx2"
            } else {
                "scalar"
            };
        #[cfg(target_arch = "aarch64")]
        let (fast, vector): (fn() -> bool, _) = (neon, "aarch64 neon");

        if let Ok(want) = std::env::var("UNCERTAIN_TEST_KERNEL") {
            assert_eq!(kernel_name(), want);
            assert_eq!(fast(), want != "scalar");
            return;
        }
        let path = module_path!().split_once("::").map_or("", |(_, m)| m);
        let name = std::format!("{path}::kernel_follows_the_environment");
        let exe = std::env::current_exe().unwrap_or_default();
        // A cross run (qemu) needs the same runner for the child process.
        let runner = if cfg!(target_arch = "aarch64") {
            std::env::var("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER").unwrap_or_default()
        } else {
            String::new()
        };
        for (value, want) in [
            (None, vector),
            (Some("scalar"), "scalar"),
            (Some("other"), vector),
        ] {
            let mut words = runner.split_whitespace();
            let mut child = match words.next() {
                Some(first) => {
                    let mut c = Command::new(first);
                    c.args(words).arg(&exe);
                    c
                }
                None => Command::new(&exe),
            };
            child.args([name.as_str(), "--exact"]);
            child.env("UNCERTAIN_TEST_KERNEL", want);
            match value {
                Some(v) => child.env("RICEMATH_UNCERTAIN_BATCH_KERNEL", v),
                None => child.env_remove("RICEMATH_UNCERTAIN_BATCH_KERNEL"),
            };
            let out = child.output();
            assert!(
                out.as_ref().is_ok_and(|o| o.status.success()
                    && String::from_utf8_lossy(&o.stdout).contains("1 passed")),
                "{value:?}: {out:?}"
            );
        }
    }
}
