//! Batch API: every lane equals the scalar operator bit for bit. Needs no `alloc` feature.
#![expect(
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use ricemath_uncertain::{
    BatchError, UncertainN, add_batch, batch_kernel, covariance_batch, div_batch, mul_batch,
    sub_batch, variance_batch,
};
use serde_json::Value;

type Batch<T> = fn(&[UncertainN<T, 4>], &[UncertainN<T, 4>], &mut [UncertainN<T, 4>]) -> R;
type R = Result<(), BatchError>;

fn same<T: ricemath_float::Bits>(x: &UncertainN<T, 4>, y: &UncertainN<T, 4>) {
    assert_eq!(x.nominal().bits(), y.nominal().bits(), "nominal");
    for (a, b) in x.derivatives().iter().zip(y.derivatives()) {
        assert_eq!(a.bits(), b.bits(), "derivative");
    }
    assert_eq!(x.variance().bits(), y.variance().bits(), "variance");
    assert_eq!(x.std_dev().bits(), y.std_dev().bits(), "std_dev");
    assert_eq!(format!("{x:?}"), format!("{y:?}"), "debug");
}

mod ricemath_float {
    pub trait Bits: ricemath_uncertain_float::Float {
        fn bits(self) -> u64;
    }
    impl Bits for f64 {
        fn bits(self) -> u64 {
            self.to_bits()
        }
    }
    impl Bits for f32 {
        fn bits(self) -> u64 {
            u64::from(self.to_bits())
        }
    }
}
