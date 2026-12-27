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
    let repeated = &length - length.clone();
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
    assert_eq!((&length - length.clone()).std_dev(), 0.0);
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
// ===== README examples
#[cfg(feature = "alloc")]
pub(crate) mod readme_examples {
    use core::cell::RefCell;

    thread_local! {
        static OUT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    fn emit(line: &str) {
        OUT.with(|out| {
            let mut out = out.borrow_mut();
            out.push_str(line);
            out.push('\n');
        });
    }

    // The examples call `println!`; here it writes to a buffer so that the test can read it.
    macro_rules! println {
        ($($t:tt)*) => {
            emit(&format!($($t)*))
        };
    }

    trait Finish {
        fn finish(self) -> Result<(), ricemath_uncertain::UncertainError>;
    }

    impl Finish for () {
        fn finish(self) -> Result<(), ricemath_uncertain::UncertainError> {
            Ok(())
        }
    }

    impl Finish for Result<(), ricemath_uncertain::UncertainError> {
        fn finish(self) -> Result<(), ricemath_uncertain::UncertainError> {
            self
        }
    }

    // Wraps an example that returns nothing, so that it has the type of the others.
    macro_rules! unit {
        ($f:ident) => {
            || {
                $f();
                Ok(())
            }
        };
    }

    type Example = (
        &'static str,
        fn() -> Result<(), ricemath_uncertain::UncertainError>,
    );

    // example: Uncertain::exp
    fn ex_uncertain_exp() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(1.0, 0.01)?;
        let y = x.exp();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::exp2
    fn ex_uncertain_exp2() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(3.0, 0.01)?;
        let y = x.exp2();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::exp_m1
    fn ex_uncertain_exp_m1() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01)?;
        let y = x.exp_m1();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::ln
    fn ex_uncertain_ln() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(2.0, 0.01)?;
        let y = x.ln();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::ln_1p
    fn ex_uncertain_ln_1p() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01)?;
        let y = x.ln_1p();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::log10
    fn ex_uncertain_log10() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(100.0, 0.01)?;
        let y = x.log10();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::log2
    fn ex_uncertain_log2() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(8.0, 0.01)?;
        let y = x.log2();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::sqrt
    fn ex_uncertain_sqrt() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(16.0, 0.01)?;
        let y = x.sqrt();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::cbrt
    fn ex_uncertain_cbrt() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(27.0, 0.01)?;
        let y = x.cbrt();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::sin
    fn ex_uncertain_sin() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01)?;
        let y = x.sin();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::cos
    fn ex_uncertain_cos() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01)?;
        let y = x.cos();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::tan
    fn ex_uncertain_tan() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01)?;
        let y = x.tan();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::asin
    fn ex_uncertain_asin() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01)?;
        let y = x.asin();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::acos
    fn ex_uncertain_acos() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01)?;
        let y = x.acos();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::atan
    fn ex_uncertain_atan() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(1.0, 0.01)?;
        let y = x.atan();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::sinh
    fn ex_uncertain_sinh() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(1.0, 0.01)?;
        let y = x.sinh();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::cosh
    fn ex_uncertain_cosh() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(1.0, 0.01)?;
        let y = x.cosh();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::tanh
    fn ex_uncertain_tanh() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01)?;
        let y = x.tanh();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::asinh
    fn ex_uncertain_asinh() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(1.0, 0.01)?;
        let y = x.asinh();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::acosh
    fn ex_uncertain_acosh() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(2.0, 0.01)?;
        let y = x.acosh();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::atanh
    fn ex_uncertain_atanh() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01)?;
        let y = x.atanh();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::abs
    fn ex_uncertain_abs() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(-3.0, 0.01)?;
        let y = x.abs();
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::pow
    fn ex_uncertain_pow() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let a = Uncertain::new(2.0, 0.05)?;
        let b = Uncertain::new(3.0, 0.1)?;
        let y = a.pow(&b);
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::atan2
    fn ex_uncertain_atan2() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let a = Uncertain::new(1.0, 0.02)?;
        let b = Uncertain::new(2.0, 0.02)?;
        let y = a.atan2(&b);
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::hypot
    fn ex_uncertain_hypot() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let a = Uncertain::new(3.0, 0.05)?;
        let b = Uncertain::new(4.0, 0.05)?;
        let y = a.hypot(&b);
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::log
    fn ex_uncertain_log() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(8.0, 0.1)?;
        let y = x.log(2.0);
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::powi
    fn ex_uncertain_powi() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(3.0, 0.1)?;
        let y = x.powi(2);
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::powf
    fn ex_uncertain_powf() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(4.0, 0.1)?;
        let y = x.powf(0.5);
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::new
    fn ex_uncertain_new() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let length = Uncertain::new(10.0, 0.5)?;
        println!("{} +/- {}", length.nominal(), length.std_dev());
        println!("{:?}", Uncertain::new(1.0, -0.5).err());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::from_fraction
    fn ex_uncertain_from_fraction() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{Fraction, Uncertain};
        let length = Uncertain::new(9.0, 0.3)?; // metres
        let one_third = Fraction::new(1, 3).unwrap();
        let third = Uncertain::from_fraction(one_third).unwrap();
        let part = length * third;
        println!("{:.1} +/- {:.1}", part.nominal(), part.std_dev());
        Ok(())
    }

    // example: Uncertain::exact
    fn ex_uncertain_exact() {
        use ricemath_uncertain::Uncertain;
        let factor = Uncertain::exact(2.54);
        println!("{} +/- {}", factor.nominal(), factor.std_dev());
    }

    // example: Uncertain::nominal
    fn ex_uncertain_nominal() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let length = Uncertain::new(10.0, 0.5)?;
        println!("{}", length.nominal());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::std_dev
    fn ex_uncertain_std_dev() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let length = Uncertain::new(10.0, 0.5)?;
        println!("{}", length.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::variance
    fn ex_uncertain_variance() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let length = Uncertain::new(10.0, 0.5)?;
        println!("{}", length.variance());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: Uncertain::derivatives
    fn ex_uncertain_derivatives() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let length = Uncertain::new(10.0, 0.5)?;
        let width = Uncertain::new(3.0, 0.2)?;
        let area = &length * &width;
        for (_, slope) in area.derivatives() {
            println!("{slope}");
        }
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: erf
    fn ex_erf() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{Uncertain, erf};
        let x = Uncertain::new(0.5, 0.1)?;
        let y = erf(&x);
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: erfc
    fn ex_erfc() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{Uncertain, erfc};
        let x = Uncertain::new(0.5, 0.1)?;
        let y = erfc(&x);
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: gamma
    fn ex_gamma() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{Uncertain, gamma};
        let x = Uncertain::new(3.0, 0.1)?;
        let y = gamma(&x);
        println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: covariance
    fn ex_covariance() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{Uncertain, covariance};
        let a = Uncertain::new(10.0, 0.5)?;
        let b = Uncertain::new(3.0, 0.25)?;
        let sum = &a + &b;
        println!("{}", covariance(&a, &sum));
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: correlation
    fn ex_correlation() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{Uncertain, correlation};
        let a = Uncertain::new(10.0, 0.5)?;
        let b = Uncertain::new(3.0, 0.25)?;
        let sum = &a + &b;
        println!("{:.4}", correlation(&a, &sum));
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: covariance_matrix
    fn ex_covariance_matrix() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{Uncertain, covariance_matrix};
        let a = Uncertain::new(10.0, 0.5)?;
        let b = Uncertain::new(3.0, 0.25)?;
        let sum = &a + &b;
        let values = [a, sum];
        println!("{:?}", covariance_matrix(&values));
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    #[rustfmt::skip] // same line breaks as the 72-column copy in README.md
    // example: correlated_values
    fn ex_correlated_values() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{UncertainError, correlated_values, covariance};
        let values = correlated_values(
            &[3.0, 2.0],
            &[vec![1.0, 0.5], vec![0.5, 1.0]],
        )?;
        let [a, b] = values.as_slice() else {
            return Err(UncertainError::DimensionMismatch);
        };
        println!("{}", covariance(a, b));
        println!("{:?}", correlated_values(&[3.0], &[]).err());
        Ok::<(), UncertainError>(())
    }

    #[rustfmt::skip] // same line breaks as the 72-column copy in README.md
    // example: Uncertain::propagate_numeric
    fn ex_uncertain_propagate_numeric() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(2.0, 0.1)?;
        let y = Uncertain::propagate_numeric([&x], None, |[a]| {
            Ok::<_, ()>(a * a)
        });
        if let Ok(y) = y {
            println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        }
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    #[rustfmt::skip] // same line breaks as the 72-column copy in README.md
    // example: UncertainN::input
    fn ex_uncertainn_input() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{UncertainError, UncertainN};
        let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
            .ok_or(UncertainError::InvalidStdDev)?;
        println!("{} +/- {}", x.nominal(), x.std_dev());
        println!("{}", UncertainN::<f64, 1>::input(1, 2.0, 0.1).is_none());
        Ok::<(), UncertainError>(())
    }

    // example: UncertainN::exact
    fn ex_uncertainn_exact() {
        use ricemath_uncertain::UncertainN;
        let c = UncertainN::<f64, 1>::exact(2.0);
        println!("{} +/- {}", c.nominal(), c.std_dev());
    }

    #[rustfmt::skip] // same line breaks as the 72-column copy in README.md
    // example: UncertainN::correlated
    fn ex_uncertainn_correlated() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{UncertainError, UncertainN};
        let values = UncertainN::<f64, 2>::correlated(
            [3.0, 2.0],
            [[1.0, 0.5], [0.5, 1.0]],
        );
        let Some([a, b]) = values else {
            return Err(UncertainError::NotSymmetric);
        };
        println!("{}", a.covariance(&b));
        Ok::<(), UncertainError>(())
    }

    #[rustfmt::skip] // same line breaks as the 72-column copy in README.md
    // example: UncertainN::propagate
    fn ex_uncertainn_propagate() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{UncertainError, UncertainN};
        let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
            .ok_or(UncertainError::InvalidStdDev)?;
        let y = UncertainN::propagate([&x], |[a]| Ok::<_, ()>(a * a));
        if let Ok(y) = y {
            println!("{:.4} +/- {:.4}", y.nominal(), y.std_dev());
        }
        Ok::<(), UncertainError>(())
    }

    #[rustfmt::skip] // same line breaks as the 72-column copy in README.md
    // example: UncertainN::propagate_many
    fn ex_uncertainn_propagate_many() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{UncertainError, UncertainN};
        let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
            .ok_or(UncertainError::InvalidStdDev)?;
        let y = UncertainN::propagate_many([&x], |[a]| {
            Ok::<_, ()>([a * a, a + a])
        });
        if let Ok([square, double]) = y {
            println!("{:.4} {:.4}", square.nominal(), double.nominal());
        }
        Ok::<(), UncertainError>(())
    }

    #[rustfmt::skip] // same line breaks as the 72-column copy in README.md
    // example: add_batch
    fn ex_add_batch() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{UncertainError, UncertainN, add_batch};
        let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
            .ok_or(UncertainError::InvalidStdDev)?;
        let a = [x, UncertainN::<f64, 1>::exact(3.0)];
        let b = [
            UncertainN::<f64, 1>::exact(1.0),
            UncertainN::<f64, 1>::exact(4.0),
        ];
        let mut out = [UncertainN::<f64, 1>::exact(0.0); 2];
        println!("{:?}", add_batch(&a, &b, &mut out));
        println!("{:?}", out.map(|v| v.nominal()));
        println!("{:?}", out.map(|v| v.std_dev()));
        Ok::<(), UncertainError>(())
    }

    #[rustfmt::skip] // same line breaks as the 72-column copy in README.md
    // example: sub_batch
    fn ex_sub_batch() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{UncertainError, UncertainN, sub_batch};
        let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
            .ok_or(UncertainError::InvalidStdDev)?;
        let a = [x, UncertainN::<f64, 1>::exact(3.0)];
        let b = [
            UncertainN::<f64, 1>::exact(1.0),
            UncertainN::<f64, 1>::exact(4.0),
        ];
        let mut out = [UncertainN::<f64, 1>::exact(0.0); 2];
        println!("{:?}", sub_batch(&a, &b, &mut out));
        println!("{:?}", out.map(|v| v.nominal()));
        println!("{:?}", out.map(|v| v.std_dev()));
        Ok::<(), UncertainError>(())
    }

    #[rustfmt::skip] // same line breaks as the 72-column copy in README.md
    // example: mul_batch
    fn ex_mul_batch() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{UncertainError, UncertainN, mul_batch};
        let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
            .ok_or(UncertainError::InvalidStdDev)?;
        let a = [x, UncertainN::<f64, 1>::exact(3.0)];
        let b = [
            UncertainN::<f64, 1>::exact(1.0),
            UncertainN::<f64, 1>::exact(4.0),
        ];
        let mut out = [UncertainN::<f64, 1>::exact(0.0); 2];
        println!("{:?}", mul_batch(&a, &b, &mut out));
        println!("{:?}", out.map(|v| v.nominal()));
        println!("{:?}", out.map(|v| v.std_dev()));
        Ok::<(), UncertainError>(())
    }

    #[rustfmt::skip] // same line breaks as the 72-column copy in README.md
    // example: div_batch
    fn ex_div_batch() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{UncertainError, UncertainN, div_batch};
        let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
            .ok_or(UncertainError::InvalidStdDev)?;
        let a = [x, UncertainN::<f64, 1>::exact(3.0)];
        let b = [
            UncertainN::<f64, 1>::exact(1.0),
            UncertainN::<f64, 1>::exact(4.0),
        ];
        let mut out = [UncertainN::<f64, 1>::exact(0.0); 2];
        println!("{:?}", div_batch(&a, &b, &mut out));
        println!("{:?}", out.map(|v| v.nominal()));
        println!("{:?}", out.map(|v| v.std_dev()));
        Ok::<(), UncertainError>(())
    }

    #[rustfmt::skip] // same line breaks as the 72-column copy in README.md
    // example: covariance_batch
    fn ex_covariance_batch() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{UncertainError, UncertainN, covariance_batch};
        let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
            .ok_or(UncertainError::InvalidStdDev)?;
        let a = [x, UncertainN::<f64, 1>::exact(3.0)];
        let b = [
            UncertainN::<f64, 1>::exact(1.0),
            UncertainN::<f64, 1>::exact(4.0),
        ];
        let mut out = [0.0; 2];
        println!("{:?}", covariance_batch(&a, &b, &mut out));
        println!("{:?}", out);
        Ok::<(), UncertainError>(())
    }

    #[rustfmt::skip] // same line breaks as the 72-column copy in README.md
    // example: variance_batch
    fn ex_variance_batch() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{UncertainError, UncertainN, variance_batch};
        let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1)
            .ok_or(UncertainError::InvalidStdDev)?;
        let a = [x, UncertainN::<f64, 1>::exact(3.0)];
        let mut out = [0.0; 2];
        println!("{:?}", variance_batch(&a, &mut out));
        println!("{:?}", out);
        Ok::<(), UncertainError>(())
    }

    // example: batch_kernel
    fn ex_batch_kernel() {
        use ricemath_uncertain::batch_kernel;
        let known = ["scalar", "aarch64 neon", "x86-64-v3 avx2"];
        println!("{}", known.contains(&batch_kernel()));
    }

    // example: monte_carlo
    #[cfg(feature = "mc")]
    fn ex_monte_carlo() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{Uncertain, monte_carlo};
        let length = Uncertain::new(2.0, 0.3)?;
        let mc = monte_carlo(
            &[length],
            |v| 3.0 * v.iter().sum::<f64>(),
            10_000,
            2026_1129,
        );
        println!(
            "{} samples, mean {:.2}, std {:.2}",
            mc.samples, mc.mean, mc.std_dev
        );
        println!("{:.2} to {:.2}", mc.low, mc.high);
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    // example: McResult::agrees_with
    #[cfg(feature = "mc")]
    fn ex_mcresult_agrees_with() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::{Uncertain, monte_carlo};
        let length = Uncertain::new(2.0, 0.3)?;
        let linear = 3.0 * &length;
        let mc = monte_carlo(
            &[length],
            |v| 3.0 * v.iter().sum::<f64>(),
            10_000,
            2026_1129,
        );
        println!("{}", mc.agrees_with(&linear, 0.05));
        Ok::<(), ricemath_uncertain::UncertainError>(())
    }

    #[rustfmt::skip] // same line breaks as the 72-column copy in README.md
    // example: quick start result
    fn ex_quick_start_result() -> Result<(), ricemath_uncertain::UncertainError> {
        use ricemath_uncertain::Uncertain;
        let length = Uncertain::new(10.0, 0.5)?;
        let width = Uncertain::new(3.0, 0.2)?;
        let area = &length * &width;
        println!(
            "area = {:.2} +/- {:.2} m²",
            area.nominal(),
            area.std_dev()
        );
        let repeated = &length - length.clone();
        println!(
            "length - length = {} +/- {}",
            repeated.nominal(),
            repeated.std_dev()
        );
        Ok(())
    }

    // example: quick start error
    fn ex_quick_start_error() {
        use ricemath_uncertain::Uncertain;
        match Uncertain::new(10.0, -0.5) {
            Ok(length) => println!("length = {}", length.nominal()),
            Err(error) => println!("error: {error}"),
        }
    }

    pub(crate) fn quick_entries() -> Vec<Example> {
        vec![
            ("quick start result", ex_quick_start_result),
            ("quick start error", || {
                ex_quick_start_error();
                Ok(())
            }),
        ]
    }

    pub(crate) fn entries() -> Vec<Example> {
        let mut all: Vec<Example> = Vec::new();
        all.push(("Uncertain::exp", || ex_uncertain_exp().finish()));
        all.push(("Uncertain::exp2", || ex_uncertain_exp2().finish()));
        all.push(("Uncertain::exp_m1", || ex_uncertain_exp_m1().finish()));
        all.push(("Uncertain::ln", || ex_uncertain_ln().finish()));
        all.push(("Uncertain::ln_1p", || ex_uncertain_ln_1p().finish()));
        all.push(("Uncertain::log10", || ex_uncertain_log10().finish()));
        all.push(("Uncertain::log2", || ex_uncertain_log2().finish()));
        all.push(("Uncertain::sqrt", || ex_uncertain_sqrt().finish()));
        all.push(("Uncertain::cbrt", || ex_uncertain_cbrt().finish()));
        all.push(("Uncertain::sin", || ex_uncertain_sin().finish()));
        all.push(("Uncertain::cos", || ex_uncertain_cos().finish()));
        all.push(("Uncertain::tan", || ex_uncertain_tan().finish()));
        all.push(("Uncertain::asin", || ex_uncertain_asin().finish()));
        all.push(("Uncertain::acos", || ex_uncertain_acos().finish()));
        all.push(("Uncertain::atan", || ex_uncertain_atan().finish()));
        all.push(("Uncertain::sinh", || ex_uncertain_sinh().finish()));
        all.push(("Uncertain::cosh", || ex_uncertain_cosh().finish()));
        all.push(("Uncertain::tanh", || ex_uncertain_tanh().finish()));
        all.push(("Uncertain::asinh", || ex_uncertain_asinh().finish()));
        all.push(("Uncertain::acosh", || ex_uncertain_acosh().finish()));
        all.push(("Uncertain::atanh", || ex_uncertain_atanh().finish()));
        all.push(("Uncertain::abs", || ex_uncertain_abs().finish()));
        all.push(("Uncertain::pow", || ex_uncertain_pow().finish()));
        all.push(("Uncertain::atan2", || ex_uncertain_atan2().finish()));
        all.push(("Uncertain::hypot", || ex_uncertain_hypot().finish()));
        all.push(("Uncertain::log", || ex_uncertain_log().finish()));
        all.push(("Uncertain::powi", || ex_uncertain_powi().finish()));
        all.push(("Uncertain::powf", || ex_uncertain_powf().finish()));
        all.push(("Uncertain::new", || ex_uncertain_new().finish()));
        all.push(("Uncertain::from_fraction", || {
            ex_uncertain_from_fraction().finish()
        }));
        all.push(("Uncertain::exact", unit!(ex_uncertain_exact)));
        all.push(("Uncertain::nominal", || ex_uncertain_nominal().finish()));
        all.push(("Uncertain::std_dev", || ex_uncertain_std_dev().finish()));
        all.push(("Uncertain::variance", || ex_uncertain_variance().finish()));
        all.push(("Uncertain::derivatives", || {
            ex_uncertain_derivatives().finish()
        }));
        all.push(("erf", || ex_erf().finish()));
        all.push(("erfc", || ex_erfc().finish()));
        all.push(("gamma", || ex_gamma().finish()));
        all.push(("covariance", || ex_covariance().finish()));
        all.push(("correlation", || ex_correlation().finish()));
        all.push(("covariance_matrix", || ex_covariance_matrix().finish()));
        all.push(("correlated_values", || ex_correlated_values().finish()));
        all.push(("Uncertain::propagate_numeric", || {
            ex_uncertain_propagate_numeric().finish()
        }));
        all.push(("UncertainN::input", || ex_uncertainn_input().finish()));
        all.push(("UncertainN::exact", unit!(ex_uncertainn_exact)));
        all.push(("UncertainN::correlated", || {
            ex_uncertainn_correlated().finish()
        }));
        all.push(("UncertainN::propagate", || {
            ex_uncertainn_propagate().finish()
        }));
        all.push(("UncertainN::propagate_many", || {
            ex_uncertainn_propagate_many().finish()
        }));
        all.push(("add_batch", || ex_add_batch().finish()));
        all.push(("sub_batch", || ex_sub_batch().finish()));
        all.push(("mul_batch", || ex_mul_batch().finish()));
        all.push(("div_batch", || ex_div_batch().finish()));
        all.push(("covariance_batch", || ex_covariance_batch().finish()));
        all.push(("variance_batch", || ex_variance_batch().finish()));
        all.push(("batch_kernel", unit!(ex_batch_kernel)));
        #[cfg(feature = "mc")]
        all.push(("monte_carlo", || ex_monte_carlo().finish()));
        #[cfg(feature = "mc")]
        all.push(("McResult::agrees_with", || {
            ex_mcresult_agrees_with().finish()
        }));
        all
    }

    /// Runs one example and returns what it printed.
    pub(crate) fn run(
        example: fn() -> Result<(), ricemath_uncertain::UncertainError>,
    ) -> Result<String, ricemath_uncertain::UncertainError> {
        OUT.with(|out| out.borrow_mut().clear());
        example()?;
        Ok(OUT.with(|out| out.borrow().clone()))
    }
}

/// Returns the lines of the example function in this file, without its indent.
#[cfg(feature = "alloc")]
fn source_of(source: &str, name: &str) -> String {
    let start = source
        .find(&format!("    // example: {name}\n"))
        .expect("example marker");
    let mut lines: Vec<&str> = Vec::new();
    for line in source[start..].lines().skip(1) {
        if line.starts_with("    fn ") || line.starts_with("    #[cfg") {
            continue;
        }
        if line == "    }" {
            break;
        }
        lines.push(line.strip_prefix("        ").unwrap_or(line));
    }
    if lines.last() == Some(&"Ok(())") {
        lines.pop();
    }
    lines.join("\n")
}

/// Returns the first fenced block with this language that follows `from`, and the rest.
#[cfg(feature = "alloc")]
fn block<'a>(from: &'a str, language: &str) -> (&'a str, &'a str) {
    // The fence is either "```rust" or "```rust,ignore" (the feature-gated examples).
    let plain = format!("```{language}\n");
    let ignored = format!("```{language},ignore\n");
    let (open, found) = match (from.find(&plain), from.find(&ignored)) {
        (Some(a), Some(b)) if b < a => (ignored, b),
        (Some(a), _) => (plain, a),
        (None, Some(b)) => (ignored, b),
        (None, None) => panic!("block"),
    };
    let start = found + open.len();
    let end = start + from[start..].find("\n```").expect("block end");
    (&from[start..end], &from[end + 4..])
}

#[cfg(feature = "alloc")]
#[test]
fn readme_function_examples_run_and_print_the_shown_result()
-> Result<(), ricemath_uncertain::UncertainError> {
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let entries = readme_examples::entries();
    let mut tested = 0;
    for (name, example) in &entries {
        let heading = format!("\n### `{name}`\n");
        let (_, rest) = readme.split_once(&heading).expect("README section");
        let section = rest.split("\n## ").next().unwrap_or("");
        let section = section.split("\n### ").next().unwrap_or("");
        let (_, after) = section.split_once("**Example:**").expect("Example line");
        let (code, after) = block(after, "rust");
        let (shown, _) = block(after, "text");
        let mut lines: Vec<&str> = code
            .lines()
            .filter(|line| !line.starts_with("# "))
            .collect();
        // The copied example has its own `fn main` wrapper; the source fn is its body.
        if lines
            .first()
            .is_some_and(|line| line.starts_with("fn main("))
        {
            lines.remove(0);
            lines.pop();
            if lines.last() == Some(&"Ok(())") {
                lines.pop();
            }
        }
        let visible = lines.join("\n");
        assert_eq!(visible, source_of(source, name), "code of {name}");
        let printed = readme_examples::run(*example)?;
        assert_eq!(shown, printed.trim_end(), "printed result of {name}");
        tested += 1;
    }
    let in_readme = readme
        .split("\n### `")
        .skip(1)
        .filter(|section| {
            cfg!(feature = "mc")
                || !(section.starts_with("monte_carlo`\n")
                    || section.starts_with("McResult::agrees_with`\n"))
        })
        .map(|section| section.matches("**Example:**").count())
        .sum::<usize>();
    assert_eq!(in_readme, tested, "each README example needs a tested copy");
    Ok(())
}

/// The quick start programs in README.md are complete and print what the test prints.
#[cfg(feature = "alloc")]
#[test]
fn readme_quick_start_programs_run_and_print_the_shown_result()
-> Result<(), ricemath_uncertain::UncertainError> {
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let (_, quick) = readme
        .split_once("\n## Quick start\n")
        .expect("Quick start");
    let quick = quick.split("\n## ").next().unwrap_or("");
    let mut rest = quick;
    for (name, example) in readme_examples::quick_entries() {
        let (program, after) = block(rest, "rust");
        let (shown, after) = block(after, "text");
        rest = after;
        assert!(
            program.contains("fn main()"),
            "{name} is not a complete program"
        );
        let mut position = 0;
        for line in source_of(source, name).lines().filter(|l| !l.is_empty()) {
            let found = program[position..].find(line.trim());
            assert!(found.is_some(), "{name}: line {line:?} not in the program");
            position += found.unwrap_or(0);
        }
        let printed = readme_examples::run(example)?;
        assert_eq!(shown, printed.trim_end(), "printed result of {name}");
    }
    Ok(())
}
