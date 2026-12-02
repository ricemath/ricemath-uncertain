//! Python bindings for correlation-preserving uncertainty arithmetic.
use pyo3::prelude::*;
mod errors;
mod value;

#[pymodule]
fn ricemath_uncertain_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    errors::register(m)?;
    m.add_class::<value::Uncertain>()?;
    m.add_function(wrap_pyfunction!(value::covariance, m)?)?;
    m.add_function(wrap_pyfunction!(value::correlation, m)?)?;
    m.add("__version__", ricemath_uncertain::VERSION)?;
    Ok(())
}
