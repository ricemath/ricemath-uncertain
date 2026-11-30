//! Exact boundary regressions for fixed-size and allocated uncertainty values.
use ricemath_uncertain::UncertainN;

macro_rules! fixed_boundaries {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            type U = UncertainN<$t, 2>;
            // Zero deviation and zero covariance are valid, including signed zero.
            for zero in [0.0, -0.0] {
                assert_eq!(U::input(0, 3.0, zero).unwrap().std_dev(), 0.0);
            }
            let zero = U::correlated([2.0, 3.0], [[0.0; 2]; 2]).unwrap();
            assert_eq!(zero[0].derivatives(), &[0.0, 0.0]);
            assert_eq!(zero[1].std_dev(), 0.0);
            assert!(U::correlated([0.0; 2], [[0.0, 1.0], [1.0, 4.0]]).is_none());
            assert!(U::correlated([0.0; 2], [[<$t>::INFINITY, 0.0], [0.0, 1.0]]).is_none());
            // One nonzero independent component: normalized covariance is exactly one.
            let x = U::input(0, 1.0, 2.0).unwrap();
            assert_eq!(x.correlation(&x).to_bits(), (1.0 as $t).to_bits());
            // Undefined derivatives must survive an infinite norm in either order.
            let infinite = U::input(0, 1.0, <$t>::INFINITY).unwrap();
            let undefined = U::input(1, 0.0, 1.0).unwrap().sqrt();
            assert!((infinite + undefined).std_dev().is_nan());
            let undefined = U::input(0, 0.0, 1.0).unwrap().sqrt();
            let infinite = U::input(1, 1.0, <$t>::INFINITY).unwrap();
            assert!((undefined + infinite).std_dev().is_nan());
            // Disjoint inputs have no covariance, even with an infinite derivative.
            let independent = U::input(1, 2.0, 1.0).unwrap();
            assert_eq!(
                undefined.covariance(&independent).to_bits(),
                (0.0 as $t).to_bits()
            );
            assert_eq!(
                independent.covariance(&undefined).to_bits(),
                (0.0 as $t).to_bits()
            );
        }
    };
}
fixed_boundaries!(fixed_f64_boundaries, f64);
fixed_boundaries!(fixed_f32_boundaries, f32);

macro_rules! fixed_singular {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            type U = UncertainN<$t, 3>;
            // Gram matrix of (2, 0), (1, 3), (0, 4): rank two, exact factors.
            let matrix = [[4.0, 2.0, 0.0], [2.0, 10.0, 12.0], [0.0, 12.0, 16.0]];
            let values = U::correlated([1.0, 2.0, 3.0], matrix).unwrap();
            for (value, expected) in
                values
                    .iter()
                    .zip([[2.0, 0.0, 0.0], [1.0, 3.0, 0.0], [0.0, 4.0, 0.0]])
            {
                assert_eq!(value.derivatives(), &expected);
            }
            for i in 0..3 {
                assert_eq!(values[i].nominal(), (i + 1) as $t);
                for j in 0..3 {
                    assert_eq!(
                        values[i].covariance(&values[j]).to_bits(),
                        matrix[i][j].to_bits()
                    );
                }
            }
        }
    };
}
fixed_singular!(fixed_f64_singular_covariance, f64);
fixed_singular!(fixed_f32_singular_covariance, f32);

#[test]
fn fixed_scaled_tolerance_and_negative_boundary() {
    type U = UncertainN<f64, 2>;
    // The documented tolerance is 4e-12 here, so the small pivot is clamped.
    let values = U::correlated([0.0; 2], [[4.0, 0.0], [0.0, -2e-12]]).unwrap();
    assert_eq!(values[0].std_dev().to_bits(), 2.0_f64.to_bits());
    assert_eq!(values[1].std_dev().to_bits(), 0.0_f64.to_bits());
    // At scale one the negative residual is exactly the documented tolerance.
    assert!(U::correlated([0.0; 2], [[1.0, 0.0], [0.0, -1e-12]]).is_some());
}

#[cfg(feature = "alloc")]
#[test]
fn sparse_covariance_traversal_finishes_and_counts_shared_inputs() {
    use ricemath_uncertain::{Uncertain, covariance};
    // A bounded wait catches stalled merge indices without hanging the test process.
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let a = Uncertain::new(0.0, 2.0).unwrap();
        let b = Uncertain::new(0.0, 3.0).unwrap();
        let c = Uncertain::new(0.0, 4.0).unwrap();
        let ab = &a + &b;
        let bc = &b + &c;
        let results = [
            covariance(&ab, &bc),
            covariance(&bc, &ab),
            covariance(&ab, &ab),
        ];
        send.send(results).unwrap();
    });
    // This deadline is a liveness bound, not a numerical comparison tolerance.
    let results = receive
        .recv_timeout(std::time::Duration::from_secs(1))
        .unwrap();
    assert_eq!(
        results.map(f64::to_bits),
        [9.0_f64, 9.0, 13.0].map(f64::to_bits)
    );
}

#[test]
fn fixed_f32_tolerance_accepts_boundary_and_rejects_next_value() {
    type U = UncertainN<f32, 2>;
    // At unit scale the constructor's documented tolerance is exactly 2^-17.
    let boundary = 1.0_f32 / 131_072.0;
    let outside = f32::from_bits(boundary.to_bits() + 1);
    let values = U::correlated([0.0; 2], [[1.0, 0.0], [0.0, -boundary]]).unwrap();
    assert_eq!(values[1].std_dev().to_bits(), 0.0_f32.to_bits());
    assert!(U::correlated([0.0; 2], [[1.0, 0.0], [0.0, -outside]]).is_none());
    // A zero first pivot makes the residual itself the symmetry tolerance.
    assert!(U::correlated([0.0; 2], [[0.0, boundary], [boundary, 1.0]]).is_some());
    assert!(U::correlated([0.0; 2], [[0.0, outside], [outside, 1.0]]).is_none());
    assert!(U::correlated([0.0; 2], [[0.0, 0.0], [boundary, 1.0]]).is_some());
    assert!(U::correlated([0.0; 2], [[0.0, 0.0], [outside, 1.0]]).is_none());
}

#[test]
fn fixed_f64_tolerance_rejects_next_value_outside_boundary() {
    type U = UncertainN<f64, 2>;
    // Unit-scale tolerance is documented on the constructor.
    let outside = f64::from_bits(1e-12_f64.to_bits() + 1);
    assert!(U::correlated([0.0; 2], [[1.0, 0.0], [0.0, -outside]]).is_none());
    assert!(U::correlated([0.0; 2], [[0.0, 1e-12], [1e-12, 1.0]]).is_some());
    assert!(U::correlated([0.0; 2], [[0.0, outside], [outside, 1.0]]).is_none());
    assert!(U::correlated([0.0; 2], [[0.0, 0.0], [1e-12, 1.0]]).is_some());
    assert!(U::correlated([0.0; 2], [[0.0, 0.0], [outside, 1.0]]).is_none());
}
