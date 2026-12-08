# Install pyrmathuncertain

## Install from PyPI

```sh
pip install pyrmathuncertain
```

The package needs Python 3.11 or newer.
The package has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One abi3 wheel works with Python 3.11 and with all later Python versions.
The list of wheels is in [python-wheels.md](python-wheels.md).

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathuncertain
```

On Windows (PowerShell):

```sh
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathuncertain
```

## Check the installation

Run this program.
It calculates the area of a rectangle and the standard deviation of the area.
It also shows which layer the package uses.

```python
import sys

from pyrmathuncertain import Uncertain

area = Uncertain(10.0, 0.5) * Uncertain(3.0, 0.2)
print(f"{area.nominal:.1f} {area.std_dev:.1f}")
print("pyo3" if "pyrmathuncertain._native_pyo3" in sys.modules else "ctypes")
```

The first line of the output is `30.0 2.5`.
The second line is `pyo3` when you use a wheel.

## Build from source

Build from source when no wheel matches your platform.
You need a checkout of the repository, the Rust toolchain and maturin.
The file `rust-toolchain.toml` sets the Rust channel to `stable`.
The file `python/pyproject.toml` needs `maturin>=1.16,<2`.

Run these commands from the repository root:

```sh
(cd python && maturin build --offline --locked --release -i python3 -o ../target/pyo3/wheels)
pip install --no-deps --no-index --find-links target/pyo3/wheels pyrmathuncertain
```

The first command is the build command of the repository gate.
The gate also sets `CARGO_TARGET_DIR` to the folder `target/pyo3`.
The option `--offline` tells cargo to use only the sources in its local cache.
The build makes a file `pyrmathuncertain-0.1.0-cp311-abi3-<platform>.whl` in `target/pyo3/wheels`.

## Use a self-built C library

The package has a second layer that uses `ctypes`.
The package uses this layer when it cannot import the compiled module.
This layer needs the C library `ricemath_uncertain_capi`.
The wheel does not hold this library.

Set the environment variable `RICEMATH_UNCERTAIN_LIB` to the path of your self-built C library.
Set it before you import the package.
Build the C library from the repository root with this command:

```sh
cargo build --release -p ricemath-uncertain-capi
```

The library is `target/release/libricemath_uncertain_capi.so` on Linux.
It is the `.dylib` file on macOS and `ricemath_uncertain_capi.dll` on Windows.

If `RICEMATH_UNCERTAIN_LIB` is not set, the layer looks in two places.
First it looks in the folder `_lib` next to `pyrmathuncertain/_native.py`.
Then it looks in `target/release/` of the repository.

## Error when no library is found

The `ctypes` layer raises `LibraryNotFoundError` when you import the package.
`LibraryNotFoundError` is a subclass of `OSError`.
The message starts with `Cannot load the C library` and the path that it tried.
The message also shows the value of `RICEMATH_UNCERTAIN_LIB` and the two other paths.
The original error is in `__cause__`.
The compiled module needs no C library, so a wheel does not raise this error.

## Uninstall

```sh
pip uninstall pyrmathuncertain
```
