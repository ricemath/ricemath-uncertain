# pyrmathuncertain

Measurement uncertainty and error propagation for Python. The package calls the
C library of ricemath-uncertain (Rust) through ctypes; the wheel holds that library
in `pyrmathuncertain/_lib/`. It has no runtime dependency.

```sh
pip install pyrmathuncertain
```

```python
import pyrmathuncertain
```

Source, API and licence: https://github.com/ricemath/ricemath-uncertain-rust
(see `docs/python.md`). Licence: MIT OR Apache-2.0.
