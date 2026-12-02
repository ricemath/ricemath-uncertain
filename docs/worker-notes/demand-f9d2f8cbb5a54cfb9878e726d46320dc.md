Plan: add Uncertain.derivative, __pow__/__rpow__, NotAnInputError to pyo3 package, with test_derivative.py.
Wrote value.rs, errors.rs, stub, test. lib.rs needs no change (errors::register adds the exception).
Running tools/gate.sh; fix any fmt/clippy/test failures next.
