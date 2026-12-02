use pyo3::prelude::*;
use ricemath_uncertain::Uncertain as CoreValue;

#[pyclass(frozen, name = "Uncertain", module = "ricemath_uncertain_pyo3")]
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
}

#[pymethods]
impl Uncertain {
    #[new]
    fn new(py: Python<'_>, nominal: f64, std_dev: f64) -> PyResult<Self> {
        CoreValue::new(nominal, std_dev)
            .map(Self)
            .map_err(|e| super::errors::convert(py, e))
    }
    #[staticmethod]
    fn exact(value: f64) -> Self {
        Self(CoreValue::exact(value))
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
    fn __truediv__(&self, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        self.binary(other, |a, b| a / b, false)
    }
    fn __rtruediv__(&self, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        self.binary(other, |a, b| a / b, true)
    }
}

#[pyfunction]
pub(crate) fn covariance(a: &Uncertain, b: &Uncertain) -> f64 {
    ricemath_uncertain::covariance(&a.0, &b.0)
}
#[pyfunction]
pub(crate) fn correlation(a: &Uncertain, b: &Uncertain) -> f64 {
    ricemath_uncertain::correlation(&a.0, &b.0)
}
