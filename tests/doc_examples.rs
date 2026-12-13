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

// The README example blocks, as tested copies. Generated from the README blocks; the output of each is compared with the text block after the README block.
#[cfg(feature = "mc")]
pub mod readme_examples {
    #![allow(
        missing_docs,
        unused_imports,
        unused_variables,
        clippy::print_stdout,
        clippy::unwrap_used,
        clippy::pedantic,
        clippy::nursery,
        clippy::restriction,
        clippy::too_many_lines
    )]
    use std::cell::RefCell;
    use std::fmt::Write as _;

    thread_local! { pub static OUT: RefCell<String> = const { RefCell::new(String::new()) }; }

    macro_rules! println {
        ($($t:tt)*) => { OUT.with(|o| writeln!(o.borrow_mut(), $($t)*).unwrap()) };
    }

    pub mod quick_start_result {
        use super::*;
        use ricemath_uncertain::{Uncertain, UncertainError};

        fn main() -> Result<(), UncertainError> {
            let length = Uncertain::new(10.0, 0.5)?; // metres
            let width = Uncertain::new(3.0, 0.2)?; // metres
            let area = &length * &width; // square metres
            println!("area = {} +/- {}", area.nominal(), area.std_dev());
            let repeated = &length - &length;
            println!(
                "length - length = {} +/- {}",
                repeated.nominal(),
                repeated.std_dev()
            );
            Ok(())
        }
        pub fn run() {
            main().unwrap();
        }
    }
    pub mod quick_start_error {
        use super::*;
        use ricemath_uncertain::{Uncertain, UncertainError};

        fn main() {
            match Uncertain::new(3.0, -0.5) {
                Ok(_) => println!("made a value"),
                Err(UncertainError::InvalidStdDev) => {
                    println!("the standard deviation must be zero or more")
                }
                Err(other) => println!("other error: {other:?}"),
            }
        }
        pub fn run() {
            let _ = main();
        }
    }
    pub fn ex_uncertain_new() {
        use ricemath_uncertain::Uncertain;
        let length = Uncertain::new(10.0, 0.5).unwrap();
        println!("{} +/- {}", length.nominal(), length.std_dev());
        let bad = Uncertain::new(10.0, -0.5);
        println!("{:?}", bad.err());
    }
    pub fn ex_uncertain_exact() {
        use ricemath_uncertain::Uncertain;
        let factor = Uncertain::exact(2.54);
        println!("{} +/- {}", factor.nominal(), factor.std_dev());
    }
    pub fn ex_uncertain_nominal() {
        use ricemath_uncertain::Uncertain;
        let length = Uncertain::new(10.0, 0.5).unwrap();
        println!("{}", length.nominal());
    }
    pub fn ex_uncertain_std_dev() {
        use ricemath_uncertain::Uncertain;
        let length = Uncertain::new(10.0, 0.5).unwrap();
        println!("{}", length.std_dev());
    }
    pub fn ex_uncertain_variance() {
        use ricemath_uncertain::Uncertain;
        let length = Uncertain::new(10.0, 0.5).unwrap();
        println!("{}", length.variance());
    }
    pub fn ex_uncertain_derivatives() {
        use ricemath_uncertain::Uncertain;
        let length = Uncertain::new(10.0, 0.5).unwrap();
        let width = Uncertain::new(3.0, 0.2).unwrap();
        let area = &length * &width;
        for (_id, slope) in area.derivatives() {
            println!("slope {slope}");
        }
    }
    pub fn ex_uncertain_powi() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(3.0, 0.1).unwrap();
        let y = x.powi(2);
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_powf() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(4.0, 0.1).unwrap();
        let y = x.powf(0.5);
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_pow() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(3.0, 0.1).unwrap();
        let e = Uncertain::new(2.0, 0.05).unwrap();
        let y = x.pow(&e);
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_log() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(100.0, 1.0).unwrap();
        let y = x.log(10.0);
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_atan2() {
        use ricemath_uncertain::Uncertain;
        let north = Uncertain::new(1.0, 0.05).unwrap();
        let east = Uncertain::new(2.0, 0.05).unwrap();
        let y = north.atan2(&east);
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_hypot() {
        use ricemath_uncertain::Uncertain;
        let a = Uncertain::new(3.0, 0.1).unwrap();
        let b = Uncertain::new(4.0, 0.1).unwrap();
        let y = a.hypot(&b);
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_abs() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(-2.0, 0.1).unwrap();
        let y = x.abs();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_exp() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.exp();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_exp2() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.exp2();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_exp_m1() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.exp_m1();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_ln() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.ln();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_ln_1p() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.ln_1p();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_log10() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.log10();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_log2() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.log2();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_sqrt() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(4.0, 0.1).unwrap();
        let y = x.sqrt();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_cbrt() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(8.0, 0.1).unwrap();
        let y = x.cbrt();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_sin() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.sin();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_cos() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.cos();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_tan() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.tan();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_asin() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.asin();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_acos() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.acos();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_atan() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.atan();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_sinh() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.sinh();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_cosh() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.cosh();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_tanh() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.tanh();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_asinh() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.asinh();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_acosh() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(2.0, 0.01).unwrap();
        let y = x.acosh();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertain_atanh() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = x.atanh();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_erf() {
        use ricemath_uncertain::{Uncertain, erf};
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = erf(&x);
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_erfc() {
        use ricemath_uncertain::{Uncertain, erfc};
        let x = Uncertain::new(0.5, 0.01).unwrap();
        let y = erfc(&x);
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_gamma() {
        use ricemath_uncertain::{Uncertain, gamma};
        let x = Uncertain::new(3.0, 0.1).unwrap();
        let y = gamma(&x);
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_covariance() {
        use ricemath_uncertain::{Uncertain, covariance};
        let length = Uncertain::new(10.0, 0.5).unwrap();
        let width = Uncertain::new(3.0, 0.2).unwrap();
        let sum = &length + &width;
        println!("{}", covariance(&length, &sum));
    }
    pub fn ex_correlation() {
        use ricemath_uncertain::{Uncertain, correlation};
        let length = Uncertain::new(10.0, 0.5).unwrap();
        let width = Uncertain::new(3.0, 0.2).unwrap();
        let sum = &length + &width;
        println!("{}", correlation(&length, &sum));
    }
    pub fn ex_covariance_matrix() {
        use ricemath_uncertain::{Uncertain, covariance_matrix};
        let length = Uncertain::new(10.0, 0.5).unwrap();
        let width = Uncertain::new(3.0, 0.2).unwrap();
        let sum = &length + &width;
        let matrix = covariance_matrix(&[length, sum]);
        println!("{matrix:?}");
    }
    pub fn ex_correlated_values() {
        use ricemath_uncertain::{correlated_values, covariance};
        let inputs = correlated_values(&[3.0, 2.0], &[vec![1.0, 0.5], vec![0.5, 1.0]]).unwrap();
        println!("{}", covariance(&inputs[0], &inputs[1]));
        let bad = correlated_values(&[3.0], &[]);
        println!("{:?}", bad.err());
    }
    pub fn ex_uncertain_propagate_numeric() {
        use ricemath_uncertain::Uncertain;
        let x = Uncertain::new(2.0, 0.1).unwrap();
        let y = Uncertain::propagate_numeric([&x], None, |[a]| Ok::<_, ()>(a * a)).unwrap();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertainn_input() {
        use ricemath_uncertain::UncertainN;
        let length = UncertainN::<f64, 2>::input(0, 10.0, 0.5).unwrap();
        println!("{} +/- {}", length.nominal(), length.std_dev());
        println!("{}", UncertainN::<f64, 2>::input(2, 10.0, 0.5).is_none());
    }
    pub fn ex_uncertainn_exact() {
        use ricemath_uncertain::UncertainN;
        let factor = UncertainN::<f64, 2>::exact(2.54);
        println!("{} +/- {}", factor.nominal(), factor.std_dev());
    }
    pub fn ex_uncertainn_correlated() {
        use ricemath_uncertain::UncertainN;
        let [a, b] =
            UncertainN::<f64, 2>::correlated([3.0, 2.0], [[1.0, 0.5], [0.5, 1.0]]).unwrap();
        println!("{}", a.covariance(&b));
    }
    pub fn ex_uncertainn_propagate() {
        use ricemath_uncertain::UncertainN;
        let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1).unwrap();
        let y = UncertainN::<f64, 1>::propagate([&x], |[a]| Ok::<_, ()>(a * a)).unwrap();
        println!("{} +/- {}", y.nominal(), y.std_dev());
    }
    pub fn ex_uncertainn_propagate_many() {
        use ricemath_uncertain::UncertainN;
        let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1).unwrap();
        let [a, b] =
            UncertainN::<f64, 1>::propagate_many([&x], |[v]| Ok::<_, ()>([v, v * v])).unwrap();
        println!("{}", a.covariance(&b));
    }
    pub fn ex_add_batch() {
        use ricemath_uncertain::{UncertainN, add_batch};
        let a = [
            UncertainN::<f64, 2>::input(0, 10.0, 0.5).unwrap(),
            UncertainN::<f64, 2>::input(0, 12.0, 0.5).unwrap(),
        ];
        let b = [
            UncertainN::<f64, 2>::input(1, 3.0, 0.2).unwrap(),
            UncertainN::<f64, 2>::input(1, 4.0, 0.2).unwrap(),
        ];
        let mut out = [UncertainN::<f64, 2>::exact(0.0); 2];
        add_batch(&a, &b, &mut out).unwrap();
        println!("{} +/- {}", out[1].nominal(), out[1].std_dev());
        let mut short = [UncertainN::<f64, 2>::exact(0.0); 1];
        println!("{:?}", add_batch(&a, &b, &mut short));
    }
    pub fn ex_sub_batch() {
        use ricemath_uncertain::{UncertainN, sub_batch};
        let a = [
            UncertainN::<f64, 2>::input(0, 10.0, 0.5).unwrap(),
            UncertainN::<f64, 2>::input(0, 12.0, 0.5).unwrap(),
        ];
        let b = [
            UncertainN::<f64, 2>::input(1, 3.0, 0.2).unwrap(),
            UncertainN::<f64, 2>::input(1, 4.0, 0.2).unwrap(),
        ];
        let mut out = [UncertainN::<f64, 2>::exact(0.0); 2];
        sub_batch(&a, &b, &mut out).unwrap();
        println!("{} +/- {}", out[1].nominal(), out[1].std_dev());
        let mut short = [UncertainN::<f64, 2>::exact(0.0); 1];
        println!("{:?}", sub_batch(&a, &b, &mut short));
    }
    pub fn ex_mul_batch() {
        use ricemath_uncertain::{UncertainN, mul_batch};
        let a = [
            UncertainN::<f64, 2>::input(0, 10.0, 0.5).unwrap(),
            UncertainN::<f64, 2>::input(0, 12.0, 0.5).unwrap(),
        ];
        let b = [
            UncertainN::<f64, 2>::input(1, 3.0, 0.2).unwrap(),
            UncertainN::<f64, 2>::input(1, 4.0, 0.2).unwrap(),
        ];
        let mut out = [UncertainN::<f64, 2>::exact(0.0); 2];
        mul_batch(&a, &b, &mut out).unwrap();
        println!("{} +/- {}", out[1].nominal(), out[1].std_dev());
        let mut short = [UncertainN::<f64, 2>::exact(0.0); 1];
        println!("{:?}", mul_batch(&a, &b, &mut short));
    }
    pub fn ex_div_batch() {
        use ricemath_uncertain::{UncertainN, div_batch};
        let a = [
            UncertainN::<f64, 2>::input(0, 10.0, 0.5).unwrap(),
            UncertainN::<f64, 2>::input(0, 12.0, 0.5).unwrap(),
        ];
        let b = [
            UncertainN::<f64, 2>::input(1, 3.0, 0.2).unwrap(),
            UncertainN::<f64, 2>::input(1, 4.0, 0.2).unwrap(),
        ];
        let mut out = [UncertainN::<f64, 2>::exact(0.0); 2];
        div_batch(&a, &b, &mut out).unwrap();
        println!("{} +/- {}", out[1].nominal(), out[1].std_dev());
        let mut short = [UncertainN::<f64, 2>::exact(0.0); 1];
        println!("{:?}", div_batch(&a, &b, &mut short));
    }
    pub fn ex_covariance_batch() {
        use ricemath_uncertain::{UncertainN, covariance_batch};
        let a = [
            UncertainN::<f64, 2>::input(0, 10.0, 0.5).unwrap(),
            UncertainN::<f64, 2>::input(0, 12.0, 0.5).unwrap(),
        ];
        let b = [
            UncertainN::<f64, 2>::input(1, 3.0, 0.2).unwrap(),
            UncertainN::<f64, 2>::input(1, 4.0, 0.2).unwrap(),
        ];
        let mut out = [0.0; 2];
        covariance_batch(&a, &a, &mut out).unwrap();
        println!("{out:?}");
        let mut short = [0.0; 1];
        println!("{:?}", covariance_batch(&a, &b, &mut short));
    }
    pub fn ex_variance_batch() {
        use ricemath_uncertain::{UncertainN, variance_batch};
        let b = [
            UncertainN::<f64, 2>::input(1, 3.0, 0.2).unwrap(),
            UncertainN::<f64, 2>::input(1, 4.0, 0.2).unwrap(),
        ];
        let mut out = [0.0; 2];
        variance_batch(&b, &mut out).unwrap();
        println!("{out:?}");
        let mut short = [0.0; 1];
        println!("{:?}", variance_batch(&b, &mut short));
    }
    pub fn ex_batch_kernel() {
        use ricemath_uncertain::batch_kernel;
        let name = batch_kernel();
        println!(
            "{}",
            ["scalar", "x86-64-v3 avx2", "aarch64 neon"].contains(&name)
        );
    }
    pub fn ex_monte_carlo() {
        use ricemath_uncertain::{Uncertain, monte_carlo};
        let length = Uncertain::new(2.0, 0.3).unwrap();
        let result = monte_carlo(&[length], |v| v[0] * v[0], 200_000, 20_261_129);
        println!(
            "{} samples, mean {:.3}, std dev {:.3}",
            result.samples, result.mean, result.std_dev
        );
    }
    pub fn ex_mcresult_agrees_with() {
        use ricemath_uncertain::{Uncertain, monte_carlo};
        let length = Uncertain::new(2.0, 0.3).unwrap();
        let linear = 3.0 * &length;
        let result = monte_carlo(&[length], |v| 3.0 * v[0], 200_000, 20_261_129);
        println!("{}", result.agrees_with(&linear, 0.02));
    }

    pub const RUNNERS: &[(&str, fn())] = &[
        ("Get a result", quick_start_result::run),
        ("Show an error", quick_start_error::run),
        ("Uncertain::new", ex_uncertain_new),
        ("Uncertain::exact", ex_uncertain_exact),
        ("Uncertain::nominal", ex_uncertain_nominal),
        ("Uncertain::std_dev", ex_uncertain_std_dev),
        ("Uncertain::variance", ex_uncertain_variance),
        ("Uncertain::derivatives", ex_uncertain_derivatives),
        ("Uncertain::powi", ex_uncertain_powi),
        ("Uncertain::powf", ex_uncertain_powf),
        ("Uncertain::pow", ex_uncertain_pow),
        ("Uncertain::log", ex_uncertain_log),
        ("Uncertain::atan2", ex_uncertain_atan2),
        ("Uncertain::hypot", ex_uncertain_hypot),
        ("Uncertain::abs", ex_uncertain_abs),
        ("Uncertain::exp", ex_uncertain_exp),
        ("Uncertain::exp2", ex_uncertain_exp2),
        ("Uncertain::exp_m1", ex_uncertain_exp_m1),
        ("Uncertain::ln", ex_uncertain_ln),
        ("Uncertain::ln_1p", ex_uncertain_ln_1p),
        ("Uncertain::log10", ex_uncertain_log10),
        ("Uncertain::log2", ex_uncertain_log2),
        ("Uncertain::sqrt", ex_uncertain_sqrt),
        ("Uncertain::cbrt", ex_uncertain_cbrt),
        ("Uncertain::sin", ex_uncertain_sin),
        ("Uncertain::cos", ex_uncertain_cos),
        ("Uncertain::tan", ex_uncertain_tan),
        ("Uncertain::asin", ex_uncertain_asin),
        ("Uncertain::acos", ex_uncertain_acos),
        ("Uncertain::atan", ex_uncertain_atan),
        ("Uncertain::sinh", ex_uncertain_sinh),
        ("Uncertain::cosh", ex_uncertain_cosh),
        ("Uncertain::tanh", ex_uncertain_tanh),
        ("Uncertain::asinh", ex_uncertain_asinh),
        ("Uncertain::acosh", ex_uncertain_acosh),
        ("Uncertain::atanh", ex_uncertain_atanh),
        ("erf", ex_erf),
        ("erfc", ex_erfc),
        ("gamma", ex_gamma),
        ("covariance", ex_covariance),
        ("correlation", ex_correlation),
        ("covariance_matrix", ex_covariance_matrix),
        ("correlated_values", ex_correlated_values),
        (
            "Uncertain::propagate_numeric",
            ex_uncertain_propagate_numeric,
        ),
        ("UncertainN::input", ex_uncertainn_input),
        ("UncertainN::exact", ex_uncertainn_exact),
        ("UncertainN::correlated", ex_uncertainn_correlated),
        ("UncertainN::propagate", ex_uncertainn_propagate),
        ("UncertainN::propagate_many", ex_uncertainn_propagate_many),
        ("add_batch", ex_add_batch),
        ("sub_batch", ex_sub_batch),
        ("mul_batch", ex_mul_batch),
        ("div_batch", ex_div_batch),
        ("covariance_batch", ex_covariance_batch),
        ("variance_batch", ex_variance_batch),
        ("batch_kernel", ex_batch_kernel),
        ("monte_carlo", ex_monte_carlo),
        ("McResult::agrees_with", ex_mcresult_agrees_with),
    ];
}

#[cfg(feature = "mc")]
fn readme_blocks() -> Vec<(String, String, String)> {
    // (heading, rust block, text block) in README order.
    let readme = include_str!("../README.md");
    let mut found = Vec::new();
    let mut heading = String::new();
    let mut lines = readme.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(h) = line.strip_prefix("### ") {
            heading = h.trim_matches('`').to_string();
        }
        if line.starts_with("```rust") {
            let mut code = String::new();
            for l in lines.by_ref().take_while(|l| *l != "```") {
                code.push_str(l);
                code.push('\n');
            }
            while lines.next_if(|l| l.is_empty()).is_some() {}
            assert_eq!(
                lines.next(),
                Some("```text"),
                "no output block after {heading}"
            );
            let mut output = String::new();
            for l in lines.by_ref().take_while(|l| *l != "```") {
                output.push_str(l);
                output.push('\n');
            }
            found.push((heading.clone(), code, output));
        }
    }
    found
}

#[cfg(feature = "mc")]
fn run_example(run: fn()) -> String {
    readme_examples::OUT.with(|o| o.borrow_mut().clear());
    run();
    readme_examples::OUT.with(|o| o.borrow().clone())
}

#[cfg(feature = "mc")]
#[test]
fn each_readme_example_runs_and_gives_the_printed_result() {
    let blocks = readme_blocks();
    assert!(
        blocks.len() > 60,
        "too few README examples: {}",
        blocks.len()
    );
    let source: Vec<&str> = include_str!("doc_examples.rs")
        .lines()
        .map(str::trim)
        .collect();
    for (heading, code, output) in blocks {
        let wanted: Vec<&str> = code.lines().map(str::trim).collect();
        assert!(
            source.windows(wanted.len()).any(|w| w == wanted.as_slice()),
            "{heading}: no tested copy of the README example"
        );
        let run = readme_examples::RUNNERS.iter().find(|(k, _)| *k == heading);
        let (_, run) = run.unwrap_or_else(|| panic!("{heading}: no runner"));
        assert_eq!(
            run_example(*run),
            output,
            "{heading}: printed result differs"
        );
    }
}

#[cfg(feature = "mc")]
#[test]
fn every_runner_has_a_readme_example() {
    let headings: Vec<String> = readme_blocks().into_iter().map(|b| b.0).collect();
    for (key, _) in readme_examples::RUNNERS {
        assert!(headings.iter().any(|h| h == key), "{key}: not in README");
    }
}

#[cfg(feature = "mc")]
#[test]
#[ignore = "prints the outputs of the README examples for the page writer"]
fn print_readme_outputs() {
    for (key, run) in readme_examples::RUNNERS {
        println!("OUT\t{key}\t{:?}", run_example(*run));
    }
}
