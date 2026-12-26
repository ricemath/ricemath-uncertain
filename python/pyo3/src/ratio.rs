//! The ratio interval of the core: a kind and two limits; a limit that does not exist is None.
use crate::errors::UncertainError;
use crate::value::Uncertain;
use pyo3::prelude::*;
use ricemath_uncertain::ratio::{self, RatioError, RatioInterval as Core};

#[pyclass(frozen, eq, get_all, module = "pyrmathuncertain")]
#[derive(Debug, PartialEq)]
pub(crate) struct RatioInterval {
    kind: String,
    low: Option<f64>,
    high: Option<f64>,
}

#[pymethods]
impl RatioInterval {
    #[new]
    fn new(kind: String, low: Option<f64>, high: Option<f64>) -> Self {
        Self { kind, low, high }
    }

    fn __repr__(&self) -> String {
        format!(
            "RatioInterval(kind={:?}, low={:?}, high={:?})",
            self.kind, self.low, self.high
        )
    }
}

fn view(interval: Core<f64>) -> RatioInterval {
    let (kind, low, high) = match interval {
        Core::Bounded { lower, upper } => ("Bounded", Some(lower), Some(upper)),
        Core::Outside { at_most, at_least } => ("Outside", Some(at_most), Some(at_least)),
        Core::AtMost(x) => ("AtMost", None, Some(x)),
        Core::AtLeast(x) => ("AtLeast", Some(x), None),
        _ => ("Unlimited", None, None),
    };
    RatioInterval {
        kind: kind.to_string(),
        low,
        high,
    }
}

fn convert(error: RatioError) -> PyErr {
    let name = match error {
        RatioError::NonFinite => "ratio_non_finite",
        RatioError::NegativeStdDev => "ratio_negative_std_dev",
        RatioError::InvalidCorrelation => "ratio_invalid_correlation",
        RatioError::InvalidFactor => "ratio_invalid_factor",
        RatioError::ZeroDenominator => "ratio_zero_denominator",
        _ => "unknown_error",
    };
    UncertainError::new_err(format!("{name}: {error}"))
}

#[pyfunction]
pub(crate) fn ratio_interval(
    a: f64,
    u_a: f64,
    b: f64,
    u_b: f64,
    correlation: f64,
    k: f64,
) -> PyResult<RatioInterval> {
    ratio::ratio_interval(a, u_a, b, u_b, correlation, k)
        .map(view)
        .map_err(convert)
}

#[pyfunction]
pub(crate) fn ratio_interval_of(a: &Uncertain, b: &Uncertain, k: f64) -> PyResult<RatioInterval> {
    ratio::ratio_interval_of(a.core(), b.core(), k)
        .map(view)
        .map_err(convert)
}
