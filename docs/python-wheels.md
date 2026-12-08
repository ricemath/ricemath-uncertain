# pyrmathuncertain wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel for each row of this table.
It uses maturin on each runner.
Each wheel is an abi3 wheel for Python 3.11 and newer.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux` |
| macOS | x86_64 | `macos-15-intel` | `macosx` |
| macOS | arm64 | `macos-15` | `macosx` |
| Windows | amd64 | `windows-2022` | `win_amd64` |

Each wheel has the Python tag `cp311-abi3`.
The workflow builds no `musllinux` wheel and no `py3-none` wheel.
A local build on a Linux x86_64 machine made the file `pyrmathuncertain-0.1.0-cp311-abi3-manylinux_2_34_x86_64.whl`.
The workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0` for macOS.
The workflow and `python/pyproject.toml` set no minimum glibc version.

## What is inside a wheel

A wheel holds these files in the folder `pyrmathuncertain`:

- the compiled pyo3 module `_native_pyo3.abi3.so` (a `.pyd` file on Windows)
- the type stub `_native_pyo3.pyi` of the compiled module
- the package files `__init__.py` and `__init__.pyi`
- the `ctypes` layer: `_ctypes.py`, `_native.py`, `_value.py`, `_mc.py`, `_errors.py` and `_library_error.py`
- the marker file `py.typed`

A wheel does not hold a C library.
The `ctypes` layer works in a wheel only if you set `RICEMATH_UNCERTAIN_LIB`.
The `.dist-info` folder of the wheel holds the two licence files and a software bill of materials file.

## Dependencies

The package has no runtime dependency.
The list `dependencies` in `python/pyproject.toml` is empty.
The build needs `maturin>=1.16,<2`.

## Source distribution

The workflow builds no source distribution.
It keeps only the wheels.
To build from source, read [python-install.md](python-install.md).

## What the workflow does with a release

The workflow runs when you push a tag that starts with `v`.
You can also start it by hand.
It builds the wheels and installs each wheel.
Then it runs the replay test `python/tests/test_replay.py` on the installed wheel.
It keeps the wheels as workflow artifacts.
The workflow has no publish step and uses no secret.
