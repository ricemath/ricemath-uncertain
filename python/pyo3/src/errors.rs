use pyo3::{exceptions::PyException, prelude::*};
use ricemath_uncertain::UncertainError as CoreError;

pyo3::create_exception!(ricemath_uncertain_pyo3, UncertainError, PyException);

macro_rules! errors {
    ($($variant:ident, $class:ident, $status:literal, $name:literal);+ $(;)?) => {
        $(pyo3::create_exception!(ricemath_uncertain_pyo3, $class, UncertainError);)+

        pub(crate) fn convert(error: CoreError) -> PyErr {
            let exception = match error {
                $(CoreError::$variant => $class::new_err(error.to_string()),)+
                _ => UncertainError::new_err(error.to_string()),
            };
            // Class attributes supply stable statuses even for directly created exceptions.
            exception
        }

        pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            let base = m.py().get_type::<UncertainError>();
            base.setattr("status", 7)?;
            base.setattr("status_name", "panic")?;
            m.add("UncertainError", base)?;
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
