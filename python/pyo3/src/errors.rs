use pyo3::{
    exceptions::{PyException, PyValueError},
    prelude::*,
    types::PyTuple,
};
use ricemath_uncertain::UncertainError as CoreError;

pyo3::create_exception!(pyrmathuncertain, UncertainError, PyException);
pyo3::create_exception!(pyrmathuncertain, LengthMismatchError, PyValueError);

pyo3::create_exception!(pyrmathuncertain, InexactIntegerError, UncertainError);
pyo3::create_exception!(pyrmathuncertain, NotAnInputError, UncertainError);

/// Builds the batch length error; `lengths` is kept as an attribute.
pub(crate) fn length_mismatch(py: Python<'_>, lengths: [usize; 7]) -> PyErr {
    let error = LengthMismatchError::new_err(format!("batch length mismatch: {lengths:?}"));
    if let Err(failure) =
        PyTuple::new(py, lengths).and_then(|lengths| error.value(py).setattr("lengths", lengths))
    {
        return failure;
    }
    error
}

macro_rules! errors {
    ($($variant:ident, $class:ident, $status:literal, $name:literal);+ $(;)?) => {
        $(pyo3::create_exception!(pyrmathuncertain, $class, UncertainError);)+

        pub(crate) fn convert(error: CoreError) -> PyErr {
            if let CoreError::InexactInteger(_) = error {
                return InexactIntegerError::new_err(error.to_string());
            }
            match error {
                $(CoreError::$variant => $class::new_err(error.to_string()),)+
                _ => UncertainError::new_err(error.to_string()),
            }
        }

        pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            // Class attributes also cover directly created exceptions.
            let base = m.py().get_type::<UncertainError>();
            base.setattr("status", 7)?;
            base.setattr("status_name", "panic")?;
            m.add("UncertainError", base)?;
            let inexact = m.py().get_type::<InexactIntegerError>();
            inexact.setattr("status", 33)?;
            inexact.setattr("status_name", "inexact_integer")?;
            m.add("InexactIntegerError", inexact)?;
            let not_an_input = m.py().get_type::<NotAnInputError>();
            not_an_input.setattr("status", 10)?;
            not_an_input.setattr("status_name", "not an input")?;
            m.add("NotAnInputError", not_an_input)?;
            m.add("LengthMismatchError", m.py().get_type::<LengthMismatchError>())?;
            $(let class = m.py().get_type::<$class>();
            class.setattr("status", $status)?;
            class.setattr("status_name", $name)?;
            m.add(stringify!($class), class)?;)+
            Ok(())
        }
    };
}

errors! {
    InvalidStdDev, InvalidStdDevError, 1, "invalid_std_dev";
    DimensionMismatch, DimensionMismatchError, 2, "dimension_mismatch";
    NonFiniteCovariance, NonFiniteCovarianceError, 3, "non_finite_covariance";
    NotSymmetric, NotSymmetricError, 4, "not_symmetric";
    NotPositiveSemidefinite, NotPositiveSemidefiniteError, 8, "not_positive_semidefinite";
    VarIdExhausted, VarIdExhaustedError, 9, "var_id_exhausted";
}
