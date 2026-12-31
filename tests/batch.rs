//! Batch API: every lane matches the scalar operator bit for bit, treating all NaNs as equal. Needs no `alloc` feature.
use ricemath_uncertain::{
    BatchError, UncertainN, add_batch, batch_kernel, covariance_batch, div_batch, mul_batch,
    sub_batch, variance_batch,
};
use serde_json::Value;

macro_rules! suite {
    ($m:ident, $cases:ident, $t:ty, $bits:ty, $conv:expr) => {
        mod $m {
            use super::*;
            type U = UncertainN<$t, 4>;
            type Op = fn(&[U], &[U], &mut [U]) -> Result<(), BatchError>;

            fn same_bits(left: $t, right: $t) -> bool {
                (left.is_nan() && right.is_nan())
                    || <$bits>::from(left.to_bits()) == <$bits>::from(right.to_bits())
            }

            #[test]
            fn compare_values_treats_nan_as_equal_but_preserves_other_bits() {
                assert!(same_bits(<$t>::NAN, -<$t>::NAN));
                assert!(!same_bits(0.0, -0.0));
                assert!(!same_bits(<$t>::NAN, 1.0));
            }

            /// All operators and covariance functions over the lanes, against the scalar code.
            fn check(pairs: &[(U, U)]) {
                let same = |x: &U, y: &U| {
                    assert!(same_bits(x.nominal(), y.nominal()), "nominal");
                    for (p, q) in x.derivatives().iter().zip(y.derivatives()) {
                        assert!(same_bits(*p, *q), "derivative");
                    }
                    assert!(same_bits(x.variance(), y.variance()), "variance");
                    assert!(same_bits(x.std_dev(), y.std_dev()), "std_dev");
                    assert_eq!(format!("{x:?}"), format!("{y:?}"), "debug");
                };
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

            #[test]
            fn $cases() {
                let root = env!("CARGO_MANIFEST_DIR");
                let text = std::fs::read_to_string(format!("{root}/tools/oracle/cases_arith.json"));
                let json: Value = serde_json::from_str(&text.unwrap()).unwrap();
                let mut used = 0;
                let conv: fn(f64) -> $t = $conv;
                for case in json["cases"].as_array().unwrap() {
                    let nominals = case["nominals"].as_array().unwrap();
                    if nominals.len() > 4 {
                        continue;
                    }
                    let (mut nom, mut cov) = ([0.0; 4], [[0.0; 4]; 4]);
                    for (i, row) in case["covariance"].as_array().unwrap().iter().enumerate() {
                        nom[i] = conv(nominals[i].as_f64().unwrap());
                        for (j, v) in row.as_array().unwrap().iter().enumerate() {
                            cov[i][j] = conv(v.as_f64().unwrap());
                        }
                    }
                    let Some(x) = U::correlated(nom, cov) else {
                        continue;
                    };
                    used += 1;
                    let two = U::exact(2.5);
                    check(&[(x[0], x[1]), (x[1], x[0]), (x[0], x[0]), (x[0], two)]);
                }
                assert!(used > 0);
            }

            #[test]
            fn chunk_edges() {
                let x = U::input(1, 1.5, 0.25).unwrap();
                let y = U::input(2, -0.5, 0.125).unwrap();
                for n in [0_usize, 1, 63, 64, 65, 200] {
                    let pairs: Vec<(U, U)> = (0..n)
                        .map(|k| {
                            let s = <$t>::from(u8::try_from(k % 7).unwrap());
                            (x * s + y, y - U::exact(s))
                        })
                        .collect();
                    check(&pairs);
                }
            }

            #[test]
            fn edge_lanes() {
                let nan = <$t>::NAN;
                let inf = <$t>::INFINITY;
                let tiny = <$t>::from_bits(1);
                let u = |n: usize, v: $t, s: $t| U::input(n, v, s).unwrap();
                let x = u(0, 2.0, 0.5);
                let values = [
                    U::exact(nan),
                    U::exact(inf),
                    U::exact(-inf),
                    U::exact(0.0),
                    U::exact(-0.0),
                    u(0, nan, 1.0),
                    u(1, inf, 1.0),
                    u(2, 3.0, tiny),
                    u(3, 1.0, 0.0),
                    x,
                    x - x,
                    x * U::exact(-0.0) + u(1, 1.0, 1.0),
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
suite!(f64_lanes, cases_lanes_equal_scalar_f64, f64, u64, |v| v);
suite!(f32_lanes, cases_lanes_equal_scalar_f32, f32, u32, |v| {
    serde_json::from_value(Value::from(v)).unwrap()
});

type Op = fn(
    &[UncertainN<f64, 2>],
    &[UncertainN<f64, 2>],
    &mut [UncertainN<f64, 2>],
) -> Result<(), BatchError>;

#[test]
fn length_mismatch() {
    type U = UncertainN<f64, 2>;
    let lanes = |n: usize| vec![U::input(0, 1.0, 1.0).unwrap(); n];
    let ops: [Op; 4] = [add_batch, sub_batch, mul_batch, div_batch];
    for (la, lb, lo) in [(3, 2, 3), (3, 3, 2), (2, 3, 4)] {
        let want = Err(BatchError::LengthMismatch {
            a: la,
            b: lb,
            out: lo,
        });
        for op in ops {
            let mut out = vec![U::exact(5.0); lo];
            assert_eq!(op(&lanes(la), &lanes(lb), &mut out), want);
            assert!(out.iter().all(|v| *v == U::exact(5.0)));
        }
        let mut out = vec![5.0; lo];
        assert_eq!(covariance_batch(&lanes(la), &lanes(lb), &mut out), want);
        assert!(out.iter().all(|v| v.to_bits() == 5.0_f64.to_bits()));
    }
    let mut out = [5.0; 2];
    let err = BatchError::LengthMismatch { a: 3, b: 3, out: 2 };
    let want = Err(err);
    assert_eq!(variance_batch(&lanes(3), &mut out), want);
    assert_eq!(out, [5.0; 2]);
    assert!(err.to_string().contains("mismatch"));
}

#[test]
fn kernel_name() {
    let expected = "scalar";
    #[cfg(all(feature = "std", feature = "simd"))]
    let mut expected = expected;
    #[cfg(all(feature = "std", feature = "simd"))]
    if !std::env::var("RICEMATH_UNCERTAIN_BATCH_KERNEL").is_ok_and(|v| v == "scalar") {
        #[cfg(target_arch = "x86_64")]
        if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") {
            expected = "x86-64-v3 avx2";
        }
        #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
        {
            expected = "aarch64 neon";
        }
    }
    assert_eq!(batch_kernel(), expected);
}

#[cfg(not(feature = "simd"))]
#[test]
fn default_build_uses_scalar_kernel() {
    // Given default features, when dispatch is queried, then only scalar is available.
    assert_eq!(batch_kernel(), "scalar");
}
