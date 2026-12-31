# Propagate uncertainty over slices with batch functions

Add, subtract, multiply or divide many pairs of `UncertainN` values in one call with `add_batch`, `sub_batch`, `mul_batch` and `div_batch`, and compute per-element variance and covariance with `variance_batch` and `covariance_batch`.
No feature is needed and nothing is allocated. Each lane equals the scalar operator result.

## Multiply two slices of measurements

Lengths are in m, widths are in m, and areas are in m².

```rust
use ricemath_uncertain::{BatchError, UncertainN, mul_batch, variance_batch};
let a = [
    UncertainN::<f64, 2>::input(0, 10.0, 0.5).ok_or("invalid length")?,
    UncertainN::<f64, 2>::input(0, 12.0, 0.5).ok_or("invalid length")?,
];
let b = [
    UncertainN::<f64, 2>::input(1, 3.0, 0.2).ok_or("invalid width")?,
    UncertainN::<f64, 2>::input(1, 4.0, 0.2).ok_or("invalid width")?,
];
let mut area = [UncertainN::<f64, 2>::exact(0.0); 2];
mul_batch(&a, &b, &mut area).map_err(|_| "length mismatch")?;
assert_eq!(area[0], a[0] * b[0]);
let mut variance = [0.0; 2];
variance_batch(&area, &mut variance).map_err(|_| "length mismatch")?;
assert_eq!(variance[1], area[1].variance());
let mut short = [UncertainN::<f64, 2>::exact(0.0); 1];
assert!(matches!(
    mul_batch(&a, &b, &mut short),
    Err(BatchError::LengthMismatch { a: 2, b: 2, out: 1 })
));
Ok::<(), &str>(())
```

## Inputs, units and errors

| Function | Output element | Units |
|---|---|---|
| `add_batch`, `sub_batch` | `UncertainN` | Same as inputs |
| `mul_batch` | `UncertainN` | `U·V` |
| `div_batch` | `UncertainN` | `U/V` |
| `covariance_batch` | `T` | `U·V` |
| `variance_batch` | `T` | `U²` |

All slices must have equal length; empty slices are valid.
If lengths differ, the function returns `BatchError::LengthMismatch` before it writes any output.
Pairs that share an index share an input identity, so covariance is kept.

## Check which kernel runs

`batch_kernel()` returns `"x86-64-v3 avx2"`, `"aarch64 neon"` or `"scalar"`.
The kernel does not change results. This page makes no speed claim.

## Accuracy

Results match scalar operators bit for bit, with all NaNs treated as equal; signed zero remains distinct. See [fixed-size specification](../f32.md).
The [validation report](../validation-report.json) covers allocated `Uncertain` (`f64`), not batch functions.

## Related

See [fixed-size values without an allocator](propagate-uncertainty-without-alloc.md) and [guide index](index.md).
