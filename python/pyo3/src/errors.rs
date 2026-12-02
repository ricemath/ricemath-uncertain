use pyo3::{exceptions::PyException, prelude::*};
use ricemath_uncertain::UncertainError as CoreError;

pyo3::create_exception!(
    ricemath_uncertain_pyo3,
    UncertainError,
    PyException,
    "Native uncertainty error."
);
pyo3::create_exception!(
    ricemath_uncertain_pyo3,
    InvalidStdDevError,
    UncertainError,
    "Native InvalidStdDev error."
);
pyo3::create_exception!(
    ricemath_uncertain_pyo3,
    DimensionMismatchError,
    UncertainError,
    "Native DimensionMismatch error."
);
pyo3::create_exception!(
    ricemath_uncertain_pyo3,
    NonFiniteCovarianceError,
    UncertainError,
    "Native NonFiniteCovariance error."
);
pyo3::create_exception!(
    ricemath_uncertain_pyo3,
    NotSymmetricError,
    UncertainError,
    "Native NotSymmetric error."
);
pyo3::create_exception!(
    ricemath_uncertain_pyo3,
    NotPositiveSemidefiniteError,
    UncertainError,
    "Native NotPositiveSemidefinite error."
);
pyo3::create_exception!(
    ricemath_uncertain_pyo3,
    VarIdExhaustedError,
    UncertainError,
    "Native VarIdExhausted error."
);

pub(crate) fn convert(py: Python<'_>, error: CoreError) -> PyErr {
    let (exception, status, name) = match error {
        CoreError::InvalidStdDev => (
            InvalidStdDevError::new_err(error.to_string()),
            1,
            "invalid_std_dev",
        ),
        CoreError::DimensionMismatch => (
            DimensionMismatchError::new_err(error.to_string()),
            2,
            "dimension_mismatch",
        ),
        CoreError::NonFiniteCovariance => (
            NonFiniteCovarianceError::new_err(error.to_string()),
            3,
            "non_finite_covariance",
        ),
        CoreError::NotSymmetric => (
            NotSymmetricError::new_err(error.to_string()),
            4,
            "not_symmetric",
        ),
        CoreError::NotPositiveSemidefinite => (
            NotPositiveSemidefiniteError::new_err(error.to_string()),
            8,
            "not_positive_semidefinite",
        ),
        CoreError::VarIdExhausted => (
            VarIdExhaustedError::new_err(error.to_string()),
            9,
            "var_id_exhausted",
        ),
        _ => (UncertainError::new_err(error.to_string()), 7, "panic"),
    };
    let value = exception.value(py);
    if let Err(error) = value
        .setattr("status", status)
        .and_then(|()| value.setattr("status_name", name))
    {
        return error;
    }
    exception
}

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("UncertainError", m.py().get_type::<UncertainError>())?;
    m.add(
        "InvalidStdDevError",
        m.py().get_type::<InvalidStdDevError>(),
    )?;
    m.add(
        "DimensionMismatchError",
        m.py().get_type::<DimensionMismatchError>(),
    )?;
    m.add(
        "NonFiniteCovarianceError",
        m.py().get_type::<NonFiniteCovarianceError>(),
    )?;
    m.add("NotSymmetricError", m.py().get_type::<NotSymmetricError>())?;
    m.add(
        "NotPositiveSemidefiniteError",
        m.py().get_type::<NotPositiveSemidefiniteError>(),
    )?;
    m.add(
        "VarIdExhaustedError",
        m.py().get_type::<VarIdExhaustedError>(),
    )?;
    Ok(())
}
