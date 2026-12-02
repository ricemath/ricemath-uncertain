use crate::value::Uncertain;
use pyo3::{prelude::*, types::PyTuple};
use core::cell::RefCell;

#[pyclass(frozen, eq, get_all, module = "ricemath_uncertain_pyo3")]
#[derive(Debug, PartialEq)]
pub(crate) struct McResult {
    mean: f64,
    std_dev: f64,
    low: f64,
    high: f64,
    samples: usize,
}

#[pymethods]
impl McResult {
    #[new]
    fn new(mean: f64, std_dev: f64, low: f64, high: f64, samples: usize) -> Self {
        Self {
            mean,
            std_dev,
            low,
            high,
            samples,
        }
    }
    fn agrees_with(&self, linear: &Uncertain, rel_tol: f64) -> bool {
        ricemath_uncertain::McResult {
            samples: self.samples,
            mean: self.mean,
            std_dev: self.std_dev,
            low: self.low,
            high: self.high,
        }
        .agrees_with(linear.core(), rel_tol)
    }
}

/// Calls `f` with the sample; the first failure is kept and later samples give NaN.
fn call(f: &Bound<'_, PyAny>, sample: &[f64], failure: &RefCell<Option<PyErr>>) -> f64 {
    if failure.borrow().is_some() {
        return f64::NAN;
    }
    let py = f.py();
    let outcome = PyTuple::new(py, sample)
        .and_then(|tuple| f.call1((tuple,)))
        .and_then(|result| {
            if result.is_instance(&py.import("numbers")?.getattr("Real")?)? {
                result.extract::<f64>()
            } else {
                Err(pyo3::exceptions::PyTypeError::new_err(
                    "Monte Carlo callback must return a real number",
                ))
            }
        });
    outcome.unwrap_or_else(|error| {
        *failure.borrow_mut() = Some(error);
        f64::NAN
    })
}

#[pyfunction]
#[expect(clippy::needless_pass_by_value, reason = "pyo3 extracts owned arguments")]
pub(crate) fn monte_carlo(
    inputs: Vec<PyRef<'_, Uncertain>>,
    f: &Bound<'_, PyAny>,
    samples: usize,
    seed: u64,
) -> PyResult<McResult> {
    let core: Vec<_> = inputs.iter().map(|value| value.core().clone()).collect();
    let failure = RefCell::new(None);
    let result = ricemath_uncertain::monte_carlo(&core, |v| call(f, v, &failure), samples, seed);
    if let Some(error) = failure.into_inner() {
        return Err(error);
    }
    Ok(McResult::new(
        result.mean,
        result.std_dev,
        result.low,
        result.high,
        result.samples,
    ))
}
