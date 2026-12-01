//! Executable public-API examples from the README and how-to guides.

#[cfg(feature = "alloc")]
#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_uncertain::UncertainError> {
    use ricemath_uncertain::{Uncertain, covariance};
    let length = Uncertain::new(10.0, 0.5)?;
    let width = Uncertain::new(3.0, 0.2)?;
    let area = &length * &width;
    assert_eq!(area.nominal(), 30.0);
    assert!(area.std_dev() > 0.0);
    let repeated = &length - &length;
    assert_eq!(repeated.std_dev(), 0.0);
    let sum = &length + &width;
    assert_eq!(covariance(&length, &sum), length.variance());
    Ok(())
}

#[cfg(feature = "alloc")]
#[test]
fn propagate_measurement_uncertainty_block_1() -> Result<(), ricemath_uncertain::UncertainError> {
    use ricemath_uncertain::{Uncertain, UncertainError};
    let length = Uncertain::new(10.0, 0.5)?; // m, standard deviation in m
    let width = Uncertain::new(3.0, 0.2)?; // m, independent of length
    let area = &length * &width;
    println!("area = {} +/- {} m²", area.nominal(), area.std_dev());
    assert_eq!(area.nominal(), 30.0);
    assert!(area.std_dev().is_finite());
    assert_eq!((&length - &length).std_dev(), 0.0);
    assert!(matches!(
        Uncertain::new(3.0, -0.5),
        Err(UncertainError::InvalidStdDev)
    ));
    Ok::<(), UncertainError>(())
}

#[cfg(feature = "alloc")]
#[test]
fn compute_covariance_and_correlated_inputs_block_1()
-> Result<(), ricemath_uncertain::UncertainError> {
    use ricemath_uncertain::{
        UncertainError, correlated_values, correlation, covariance, covariance_matrix,
    };
    let inputs = correlated_values(&[3.0, 2.0], &[vec![1.0, 0.5], vec![0.5, 1.0]])?;
    let [a, b] = inputs.as_slice() else {
        return Err(UncertainError::DimensionMismatch);
    };
    println!(
        "covariance = {} m²; correlation = {}",
        covariance(a, b),
        correlation(a, b)
    );
    let matrix = covariance_matrix(&inputs);
    assert_eq!(covariance(a, b), 0.5);
    assert_eq!(matrix.len(), inputs.len());
    assert!(matches!(
        correlated_values(&[3.0], &[]),
        Err(UncertainError::DimensionMismatch)
    ));
    Ok::<(), UncertainError>(())
}

#[cfg(feature = "alloc")]
#[test]
fn propagate_uncertainty_through_math_functions_block_1()
-> Result<(), ricemath_uncertain::UncertainError> {
    use ricemath_uncertain::{Uncertain, UncertainError};
    let ratio = Uncertain::new(2.0, 0.125)?; // dimensionless
    let logarithm = ratio.ln();
    println!(
        "ln(ratio) = {} +/- {} (dimensionless)",
        logarithm.nominal(),
        logarithm.std_dev()
    );
    assert!(logarithm.nominal().is_finite());
    assert!(logarithm.std_dev().is_finite());
    let edge = Uncertain::new(0.0, 0.125)?.sqrt();
    assert_eq!(edge.nominal(), 0.0);
    assert!(edge.std_dev().is_nan());
    Ok::<(), UncertainError>(())
}

#[cfg(feature = "mc")]
#[test]
fn check_uncertainty_with_monte_carlo_block_1() -> Result<(), ricemath_uncertain::UncertainError> {
    use ricemath_uncertain::{Uncertain, UncertainError, monte_carlo};
    let length = Uncertain::new(2.0, 0.3)?; // m, normal mean and standard deviation
    let linear = &length * &length; // m²
    let model = |values: &[f64]| values.first().map_or(f64::NAN, |x| x * x);
    let sampled = monte_carlo(&[length], model, 200_000, 20_261_129);
    println!(
        "linear std dev = {} m²; sampled mean = {} m²; sampled std dev = {} m²",
        linear.std_dev(),
        sampled.mean,
        sampled.std_dev
    );
    println!(
        "quantiles = [{}, {}] m²; spread agrees: {}",
        sampled.low,
        sampled.high,
        sampled.agrees_with(&linear, 0.02)
    );
    assert_eq!(sampled.samples, 200_000);
    assert!(sampled.std_dev.is_finite());
    assert!(monte_carlo(&[], |_| 1.0, 0, 20_261_129).mean.is_nan());
    assert!(monte_carlo(&[], |_| 1.0, 1, 20_261_129).std_dev.is_nan());
    Ok::<(), UncertainError>(())
}

#[test]
fn propagate_uncertainty_over_slices_with_batch_functions_block_1() -> Result<(), &'static str> {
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
}

#[test]
fn propagate_uncertainty_without_alloc_block_1() -> Result<(), &'static str> {
    use ricemath_uncertain::UncertainN;
    let length = UncertainN::<f64, 2>::input(0, 10.0, 0.5).ok_or("invalid length")?; // m
    let width = UncertainN::<f64, 2>::input(1, 3.0, 0.2).ok_or("invalid width")?; // m
    let area = length * width;
    println!("area = {} +/- {} m²", area.nominal(), area.std_dev());
    assert_eq!(area.nominal(), 30.0);
    assert!(area.std_dev().is_finite());
    assert_eq!((length - length).std_dev(), 0.0);
    assert!(UncertainN::<f64, 2>::input(2, 3.0, 0.5).is_none());
    Ok::<(), &str>(())
}
