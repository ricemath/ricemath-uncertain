use crate::errors::NotAnInputError;
use pyo3::{exceptions::PyTypeError, prelude::*, types::PyInt};
use ricemath_uncertain::Uncertain as CoreValue;

#[pyclass(frozen, name = "Uncertain", module = "pyrmathuncertain")]
#[derive(Debug)]
pub(crate) struct Uncertain(CoreValue);

impl Uncertain {
    fn binary(
        &self,
        other: &Bound<'_, PyAny>,
        op: fn(&CoreValue, &CoreValue) -> CoreValue,
        reverse: bool,
    ) -> PyResult<Py<PyAny>> {
        let py = other.py();
        let rhs = if let Ok(value) = other.extract::<PyRef<'_, Self>>() {
            value.0.clone()
        } else if other.is_instance(&py.import("numbers")?.getattr("Real")?)? {
            CoreValue::exact(other.extract::<f64>()?)
        } else {
            return Ok(py.NotImplemented());
        };
        let value = if reverse {
            op(&rhs, &self.0)
        } else {
            op(&self.0, &rhs)
        };
        Ok(Py::new(py, Self(value))?.into_any())
    }

    /// Raises `base` to `exponent`; `reverse` makes `other` the base.
    fn power(
        &self,
        other: &Bound<'_, PyAny>,
        modulo: Option<&Bound<'_, PyAny>>,
        reverse: bool,
    ) -> PyResult<Py<PyAny>> {
        let py = other.py();
        if modulo.is_some() {
            return Err(PyTypeError::new_err(
                "pow() with a modulo is not supported for Uncertain",
            ));
        }
        let value = if let Ok(value) = other.extract::<PyRef<'_, Self>>() {
            if reverse {
                value.0.pow(&self.0)
            } else {
                self.0.pow(&value.0)
            }
        } else if other.is_instance_of::<PyInt>() {
            if reverse {
                CoreValue::exact(other.extract::<f64>()?).pow(&self.0)
            } else if let Ok(exponent) = other.extract::<i32>() {
                self.0.powi(exponent)
            } else {
                self.0.powf(other.extract::<f64>()?)
            }
        } else if other.is_instance(&py.import("numbers")?.getattr("Real")?)? {
            let number = other.extract::<f64>()?;
            if reverse {
                CoreValue::exact(number).pow(&self.0)
            } else {
                self.0.powf(number)
            }
        } else {
            return Ok(py.NotImplemented());
        };
        Ok(Py::new(py, Self(value))?.into_any())
    }
}

// One `#[pymethods]` block only (no `multiple-pymethods` feature), so the macro wraps it.
macro_rules! methods {
    ($class:ident; $($unary:ident)+) => {
#[pymethods]
impl $class {
    $(fn $unary(&self) -> Self {
        Self(self.0.$unary())
    })+
    fn __abs__(&self) -> Self {
        Self(self.0.abs())
    }
    fn log(&self, base: f64) -> Self {
        Self(self.0.log(base))
    }
    fn powf(&self, exponent: f64) -> Self {
        Self(self.0.powf(exponent))
    }
    fn powi(&self, exponent: i32) -> Self {
        Self(self.0.powi(exponent))
    }
    fn pow(&self, other: &Self) -> Self {
        Self(self.0.pow(&other.0))
    }
    fn atan2(&self, other: &Self) -> Self {
        Self(self.0.atan2(&other.0))
    }
    fn hypot(&self, other: &Self) -> Self {
        Self(self.0.hypot(&other.0))
    }
    #[new]
    fn new(nominal: f64, std_dev: f64) -> PyResult<Self> {
        CoreValue::new(nominal, std_dev)
            .map(Self)
            .map_err(crate::errors::convert)
    }
    #[staticmethod]
    fn exact(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        if value.is_instance_of::<pyo3::types::PyInt>() {
            if let Ok(integer) = value.extract::<i64>() {
                return CoreValue::exact_i64(integer).map(Self).map_err(crate::errors::convert);
            }
            let nominal = value.extract::<f64>().ok();
            if let Some(nominal) = nominal {
                if nominal.is_finite() && value.eq(nominal)? {
                    return Ok(Self(CoreValue::exact(nominal)));
                }
            }
            return Err(crate::errors::InexactIntegerError::new_err(format!(
                "integer {} cannot be represented exactly", value.str()?
            )));
        }
        Ok(Self(CoreValue::exact(value.extract::<f64>()?)))
    }
    #[getter]
    fn nominal(&self) -> f64 {
        self.0.nominal()
    }
    #[getter]
    fn std_dev(&self) -> f64 {
        self.0.std_dev()
    }
    #[getter]
    fn variance(&self) -> f64 {
        self.0.variance()
    }
    fn copy(&self) -> Self {
        Self(self.0.clone())
    }
    fn __copy__(&self) -> Self {
        self.copy()
    }
    fn __neg__(&self) -> Self {
        Self(-&self.0)
    }
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let nominal = self.nominal().into_pyobject(py)?.repr()?;
        let deviation = self.std_dev().into_pyobject(py)?.repr()?;
        Ok(format!("Uncertain(nominal={nominal}, std_dev={deviation})"))
    }
    fn __add__(&self, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        self.binary(other, |a, b| a + b, false)
    }
    fn __radd__(&self, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        self.binary(other, |a, b| a + b, true)
    }
    fn __sub__(&self, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        self.binary(other, |a, b| a - b, false)
    }
    fn __rsub__(&self, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        self.binary(other, |a, b| a - b, true)
    }
    fn __mul__(&self, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        self.binary(other, |a, b| a * b, false)
    }
    fn __rmul__(&self, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        self.binary(other, |a, b| a * b, true)
    }
    fn covariance(&self, b: &Self) -> f64 {
        ricemath_uncertain::covariance(&self.0, &b.0)
    }
    fn correlation(&self, b: &Self) -> f64 {
        ricemath_uncertain::correlation(&self.0, &b.0)
    }
    fn derivative(&self, input_: &Self) -> PyResult<f64> {
        let mut pairs = input_.0.derivatives();
        let (Some((id, d)), None) = (pairs.next(), pairs.next()) else {
            return Err(NotAnInputError::new_err(
                "derivative needs a value with exactly one input",
            ));
        };
        if d == 0.0 {
            return Err(NotAnInputError::new_err("the input has a zero derivative"));
        }
        let own = self
            .0
            .derivatives()
            .find(|(other, _)| *other == id)
            .map_or(0.0, |(_, value)| value);
        Ok(own / d)
    }
    fn __pow__(
        &self,
        other: &Bound<'_, PyAny>,
        modulo: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        self.power(other, modulo, false)
    }
    fn __rpow__(
        &self,
        other: &Bound<'_, PyAny>,
        modulo: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        self.power(other, modulo, true)
    }
    fn __truediv__(&self, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        self.binary(other, |a, b| a / b, false)
    }
    fn __rtruediv__(&self, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        self.binary(other, |a, b| a / b, true)
    }
}
    };
}
// The class identifier comes from the call site so pyo3 retains its generated-code spans.
mod generated {
    use super::{
        Bound, CoreValue, IntoPyObject, NotAnInputError, Py, PyAny, PyAnyMethods, PyResult, Python,
        Uncertain, pymethods,
    };
    methods! { Uncertain;
        exp exp2 exp_m1 ln ln_1p log10 log2 sqrt cbrt sin cos tan asin acos atan sinh cosh tanh
        asinh acosh atanh abs
    }
}

impl Uncertain {
    pub(crate) fn core(&self) -> &CoreValue {
        &self.0
    }
}

macro_rules! special {
    ($($name:ident)+) => {$(
        #[pyfunction]
        pub(crate) fn $name(x: &Uncertain) -> Uncertain {
            Uncertain(ricemath_uncertain::$name(&x.0))
        }
    )+};
}
special! { erf erfc gamma }

#[pyfunction]
pub(crate) fn correlated_values(
    nominals: &Bound<'_, PyAny>,
    cov: &Bound<'_, PyAny>,
) -> PyResult<Vec<Uncertain>> {
    let nominals = nominals.extract::<Vec<f64>>()?;
    let cov = cov.extract::<Vec<Vec<f64>>>()?;
    ricemath_uncertain::correlated_values(&nominals, &cov)
        .map(|values| values.into_iter().map(Uncertain).collect())
        .map_err(super::errors::convert)
}

#[pyfunction]
pub(crate) fn covariance_matrix(values: Vec<PyRef<'_, Uncertain>>) -> Vec<Vec<f64>> {
    let core: Vec<CoreValue> = values.into_iter().map(|v| v.0.clone()).collect();
    ricemath_uncertain::covariance_matrix(&core)
}

#[pyfunction]
pub(crate) fn covariance(a: &Uncertain, b: &Uncertain) -> f64 {
    ricemath_uncertain::covariance(&a.0, &b.0)
}
#[pyfunction]
pub(crate) fn correlation(a: &Uncertain, b: &Uncertain) -> f64 {
    ricemath_uncertain::correlation(&a.0, &b.0)
}
