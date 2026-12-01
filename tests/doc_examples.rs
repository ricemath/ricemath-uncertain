//! Executable public-API examples from the README.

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
