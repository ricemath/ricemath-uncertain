"""Build the C library with cargo and put it inside the platform wheel of pyrmuncertain."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools older than 70.1
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
LIBRARY = {
    "darwin": "libricemath_uncertain_capi.dylib",
    "win32": "ricemath_uncertain_capi.dll",
}.get(sys.platform, "libricemath_uncertain_capi.so")


class BuildWithLibrary(build_py):
    """Run cargo for the C library and copy it into pyrmuncertain/_lib/ of the build."""

    def run(self) -> None:
        """Build the Python files, then the shared library, and copy the library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is not on PATH: Rust is needed to build the C library"
            raise RuntimeError(message)
        command = [cargo, "build", "--release", "--locked", "-p", "ricemath-uncertain-capi"]
        subprocess.run(command, cwd=ROOT, check=True)  # noqa: S603 - fixed argument list
        target = os.environ.get("CARGO_TARGET_DIR", str(ROOT / "target"))
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = Path(target) / triple / "release" if triple else Path(target) / "release"
        source = release / LIBRARY
        if not source.is_file():
            message = f"cargo did not write the C library: {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmuncertain" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / LIBRARY)


class PlatformDistribution(Distribution):
    """A distribution with a native library, so the wheel has a platform tag."""

    def has_ext_modules(self) -> bool:
        """Return True: the wheel holds a shared library."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


BUILD = ROOT / "target" / "pyrmuncertain-build"
setup(
    distclass=PlatformDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    options={"build": {"build_base": str(BUILD)}, "egg_info": {"egg_base": str(BUILD)}},
)
