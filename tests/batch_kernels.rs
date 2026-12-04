//! Dispatch check: every batch lane equals the scalar operator bit for bit, whichever kernel runs.
use ricemath_uncertain::{
    BatchError, UncertainN, add_batch, batch_kernel, covariance_batch, div_batch, mul_batch,
    sub_batch, variance_batch,
};

macro_rules! suite {
    ($m:ident, $t:ty) => {
        mod $m {
            use super::*;
            type U = UncertainN<$t, 3>;
            type Op = fn(&[U], &[U], &mut [U]) -> Result<(), BatchError>;

            fn same(x: &U, y: &U) {
                assert_eq!(x.nominal().to_bits(), y.nominal().to_bits(), "nominal");
                for (p, q) in x.derivatives().iter().zip(y.derivatives()) {
                    assert_eq!(p.to_bits(), q.to_bits(), "derivative");
                }
                assert_eq!(x.variance().to_bits(), y.variance().to_bits(), "variance");
                assert_eq!(format!("{x:?}"), format!("{y:?}"), "debug");
            }

            fn check(pairs: &[(U, U)]) {
                println!("kernel: {}", batch_kernel());
                let a: Vec<U> = pairs.iter().map(|p| p.0).collect();
                let b: Vec<U> = pairs.iter().map(|p| p.1).collect();
                let ops: [(Op, fn(U, U) -> U); 4] = [
                    (add_batch, |x, y| x + y),
                    (sub_batch, |x, y| x - y),
                    (mul_batch, |x, y| x * y),
                    (div_batch, |x, y| x / y),
                ];
                for (batch, scalar) in ops {
                    let mut out = vec![U::exact(7.0); a.len()];
                    batch(&a, &b, &mut out).unwrap();
                    for ((x, y), o) in a.iter().zip(&b).zip(&out) {
                        same(o, &scalar(*x, *y));
                    }
                }
                let mut cov = vec![9.0; a.len()];
                covariance_batch(&a, &b, &mut cov).unwrap();
                let mut var = vec![9.0; a.len()];
                variance_batch(&a, &mut var).unwrap();
                for (k, (x, y)) in a.iter().zip(&b).enumerate() {
                    assert_eq!(cov[k].to_bits(), x.covariance(y).to_bits(), "covariance");
                    assert_eq!(var[k].to_bits(), x.variance().to_bits(), "variance");
                }
            }

            #[cfg(feature = "simd")]
            pub(super) fn print_batch_bits() {
                for n in [0, 1, 3, 4, 7, 8, 63, 64, 65, 200] {
                    let (a, b): (Vec<_>, Vec<_>) = (0..n).map(lane).unzip();
                    let mut out = vec![U::exact(0.0); n];
                    let ops: [Op; 4] = [add_batch, sub_batch, mul_batch, div_batch];
                    for op in ops {
                        op(&a, &b, &mut out).unwrap();
                        for value in &out {
                            println!(
                                "bits:{}:{:?}:{}",
                                value.nominal().to_bits(),
                                value
                                    .derivatives()
                                    .iter()
                                    .map(|v| v.to_bits())
                                    .collect::<Vec<_>>(),
                                value.variance().to_bits()
                            );
                        }
                    }
                    let mut values = vec![0.0; n];
                    covariance_batch(&a, &b, &mut values).unwrap();
                    println!(
                        "bits:{:?}",
                        values.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
                    );
                    variance_batch(&a, &mut values).unwrap();
                    println!(
                        "bits:{:?}",
                        values.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
                    );
                }
            }

            fn lane(k: usize) -> (U, U) {
                let f = <$t>::from(u8::try_from(k % 11).unwrap());
                let x = U::input(k % 3, 1.5 + f, 0.25).unwrap();
                let y = U::input((k + 1) % 3, f - 4.0, 0.125).unwrap();
                (x * U::exact(f - 2.0) + y, y - U::exact(f))
            }

            #[test]
            fn dispatch_matches_scalar_operators() {
                let pairs: Vec<(U, U)> = (0..200).map(lane).collect();
                check(&pairs);
            }

            #[test]
            fn odd_lane_counts() {
                for n in 1..=17 {
                    let pairs: Vec<(U, U)> = (0..n).map(lane).collect();
                    check(&pairs);
                }
            }

            #[test]
            fn special_values() {
                let (nan, inf, tiny) = (<$t>::NAN, <$t>::INFINITY, <$t>::from_bits(1));
                let (e, u) = (U::exact, |n: usize, v: $t, s: $t| {
                    U::input(n, v, s).unwrap()
                });
                let x = u(0, 2.0, 0.5);
                let values = [
                    e(nan),
                    e(inf),
                    e(-inf),
                    e(0.0),
                    e(-0.0),
                    e(<$t>::MAX),
                    e(tiny),
                    u(0, nan, 1.0),
                    u(1, inf, 1.0),
                    u(2, 3.0, tiny),
                    u(1, <$t>::MAX, <$t>::MAX),
                    u(0, 1.0, 0.0),
                    x,
                    x - x,
                    x * e(-0.0) + u(1, 1.0, 1.0),
                ];
                let mut pairs = Vec::new();
                for p in &values {
                    for q in &values {
                        pairs.push((*p, *q));
                    }
                }
                check(&pairs);
            }
        }
    };
}
suite!(f64_kernels, f64);
suite!(f32_kernels, f32);

#[cfg(feature = "simd")]
#[test]
fn feature_dispatch_matches_forced_scalar_bits() {
    // Given SIMD, compare separate processes because dispatch caches the override.
    let exe = std::env::current_exe().unwrap();
    let run = |scalar: bool| {
        let mut cmd = std::process::Command::new(&exe);
        // Cross-target children need the same emulator and sysroot as Cargo's runner.
        #[cfg(target_arch = "aarch64")]
        if let Ok(runner) = std::env::var("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER") {
            let mut args = runner.split_whitespace();
            cmd = std::process::Command::new(args.next().expect("nonempty Cargo runner"));
            cmd.args(args).arg(&exe);
        }
        cmd.args(["--exact", "batch_bits_child", "--nocapture"]);
        cmd.env("RICEMATH_UNCERTAIN_BITS_CHILD", "1");
        if scalar {
            cmd.env("RICEMATH_UNCERTAIN_BATCH_KERNEL", "scalar");
        } else {
            cmd.env_remove("RICEMATH_UNCERTAIN_BATCH_KERNEL");
        }
        let result = cmd.output().expect("run batch bit-comparison child");
        assert!(
            result.status.success(),
            "batch bit-comparison child failed: {}\n{}",
            result.status,
            String::from_utf8_lossy(&result.stderr)
        );
        String::from_utf8(result.stdout)
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("bits:"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let scalar = run(true);
    assert_ne!(scalar, Vec::<String>::new());
    assert_eq!(scalar, run(false));
}

#[cfg(feature = "simd")]
#[test]
fn batch_bits_child() {
    if std::env::var_os("RICEMATH_UNCERTAIN_BITS_CHILD").is_none() {
        return;
    }
    if std::env::var("RICEMATH_UNCERTAIN_BATCH_KERNEL").is_ok_and(|v| v == "scalar") {
        assert_eq!(batch_kernel(), "scalar");
    }
    f64_kernels::print_batch_bits();
    f32_kernels::print_batch_bits();
}
