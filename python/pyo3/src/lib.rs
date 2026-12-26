//! Python bindings for correlation-preserving uncertainty arithmetic.
use pyo3::prelude::*;
mod batch;
mod errors;
mod keep;
mod mc;
mod ratio;
mod value;

#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    errors::register(m)?;
    m.add_class::<value::Uncertain>()?;
    m.add_class::<mc::McResult>()?;
    m.add_class::<ratio::RatioInterval>()?;
    m.add_function(wrap_pyfunction!(ratio::ratio_interval, m)?)?;
    m.add_function(wrap_pyfunction!(ratio::ratio_interval_of, m)?)?;
    m.add_function(wrap_pyfunction!(value::covariance, m)?)?;
    m.add_function(wrap_pyfunction!(value::correlation, m)?)?;
    m.add_function(wrap_pyfunction!(value::erf, m)?)?;
    m.add_function(wrap_pyfunction!(value::erfc, m)?)?;
    m.add_function(wrap_pyfunction!(value::gamma, m)?)?;
    m.add_function(wrap_pyfunction!(value::correlated_values, m)?)?;
    m.add_function(wrap_pyfunction!(value::covariance_matrix, m)?)?;
    m.add_function(wrap_pyfunction!(mc::monte_carlo, m)?)?;
    m.add_function(wrap_pyfunction!(batch::add_batch, m)?)?;
    m.add_function(wrap_pyfunction!(batch::sub_batch, m)?)?;
    m.add_function(wrap_pyfunction!(batch::mul_batch, m)?)?;
    m.add_function(wrap_pyfunction!(batch::div_batch, m)?)?;
    m.add_function(wrap_pyfunction!(batch::batch_kernel, m)?)?;
    m.add("__version__", ricemath_uncertain::VERSION)?;
    Ok(())
}
