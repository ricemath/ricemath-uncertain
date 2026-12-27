"""Acceptance checks for the ratio interval in Fortran, MATLAB, COBOL and the Excel XLL."""

import os
import shutil
import subprocess
from importlib import import_module
from pathlib import Path
from typing import TypedDict

# The Python test plugin is required at runtime, outside the Rust-only gate.
bdd = import_module("pytest_bdd")
pytest = import_module("pytest")

ROOT = Path(__file__).resolve().parents[1]
bdd.scenarios("features/ratio_interval_fortran_matlab_cobol_excel.feature")

PAGES = {
    "Fortran": "fortran/README.md",
    "MATLAB": "docs/matlab.md",
    "COBOL": "cobol/README.md",
    "Excel": "docs/excel-xll.md",
}
SHARED = ("docs/pages/functions.md", "docs/guide/ratio-of-two-measured-numbers.md")
# The name of each call as a user of that language writes it.
CALLS = (
    "rm_uncertain_ratio_interval",
    "ricemath.uncertain.ratio_interval",
    "UNCERTAIN.RATIO_INTERVAL",
)
XLL_TARGET = "x86_64-pc-windows-gnu"
XLL_FLAGS = ["-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", "-Icapi/include", "-Iexcel-xll/src"]
XLL_LIBS = [
    "-lkernel32",
    "-ladvapi32",
    "-lntdll",
    "-luserenv",
    "-lws2_32",
    "-lbcrypt",
    "-lsynchronization",
]


# Existing targets: the test of each language is in its own folder.
def targets() -> None:
    """Check that the test files belong to this checkout."""
    for name in (
        "fortran/test/check.f90",
        "fortran/tools/make_replay.py",
        "matlab/tests/test_ratio.m",
        "cobol/tests/ratio.cob",
        "cobol/tools/gen_ratio.py",
        "excel-xll/tests/replay.c",
        "excel-xll/tools/gen_ratio.py",
        "tests/fixtures/ratio.json",
    ):
        assert (ROOT / name).is_file(), name


bdd.given("the ratio interval acceptance targets")(targets)


class _RunOptions(TypedDict):
    """The validated command passed to subprocess by keyword."""

    args: list[str]


def run(
    command: list[str], env: dict[str, str] | None = None, cwd: Path = ROOT
) -> subprocess.CompletedProcess[str]:
    """Run an allowed test executable; a missing tool skips, it is not a pass."""
    allowed = {
        "cargo",
        "python3",
        "fpm",
        "mkoctfile",
        "octave",
        "cobc",
        "x86_64-w64-mingw32-gcc",
        "wine",
        str(ROOT / "target" / "cobol" / "ratio-static"),
    }
    if not command or command[0] not in allowed:
        msg = f"Unsupported test command: {command!r}"
        raise ValueError(msg)
    if shutil.which(command[0]) is None:
        pytest.skip(f"{command[0]} is not installed")
    # Only the repository test executables validated above reach subprocess.
    options: _RunOptions = {"args": command}
    done = subprocess.run(
        **options,
        cwd=cwd,
        env=os.environ | (env or {}),
        capture_output=True,
        text=True,
        timeout=120,
        check=False,
    )
    assert done.returncode == 0, " ".join(command) + "\n" + done.stdout + done.stderr
    return done


def capi(target: str = "") -> Path:
    """Return the C library of the release build, built when it is missing."""
    lib = ROOT / "target" / target / "release" / "libricemath_uncertain_capi.a"
    if not lib.exists():
        extra = ["--target", target] if target else []
        run(
            [
                "cargo",
                "build",
                "--offline",
                "--locked",
                "--release",
                "-p",
                "ricemath-uncertain-capi",
                *extra,
            ]
        )
    return lib


def fortran() -> subprocess.CompletedProcess[str]:
    """Replay the ratio rows through fpm test."""
    lib = capi()
    out = ROOT / "target" / "fortran"
    (out / "lib").mkdir(parents=True, exist_ok=True)
    shutil.copy(lib, out / "lib" / lib.name)
    run(["python3", "-I", "fortran/tools/make_replay.py", ".", str(out / "replay.txt")])
    flags = ["--flag", "-std=f2018 -Wall -Wextra -Werror", "--link-flag", f"-L{out / 'lib'}"]
    return run(["fpm", "test", *flags], {"RM_REPLAY": str(out / "replay.txt")}, ROOT / "fortran")


def matlab() -> subprocess.CompletedProcess[str]:
    """Replay the ratio rows in Octave through the MEX gateway."""
    lib = capi()
    (ROOT / "target" / "matlab").mkdir(parents=True, exist_ok=True)
    run(
        [
            "mkoctfile",
            "--mex",
            "-Icapi/include",
            "-Imatlab/src",
            "-Imatlab/generated",
            "matlab/src/mex_core.c",
            str(lib),
            "-ldl",
            "-lpthread",
            "-lm",
            "-o",
            "target/matlab/ricemath_uncertain_mex.mex",
        ]
    )
    code = (
        "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); "
        "[p, t] = test('matlab/tests/test_ratio.m', 'quiet'); exit(t == 0 || p < t)"
    )
    return run(["octave", "--no-gui", "--no-window-system", "--norc", "--quiet", "--eval", code])


def cobol() -> subprocess.CompletedProcess[str]:
    """Build and run the COBOL replay over the static C library."""
    lib = capi()
    out = ROOT / "target" / "cobol"
    out.mkdir(parents=True, exist_ok=True)
    run(["python3", "-I", "cobol/tools/gen_ratio.py", str(out / "ratio_cases.txt")])
    run(
        [
            "cobc",
            "-x",
            "-free",
            "-static",
            "-I",
            "cobol/copybooks",
            "-o",
            str(out / "ratio-static"),
            "cobol/tests/ratio.cob",
            str(lib),
            "-ldl",
            "-lpthread",
            "-lm",
        ]
    )
    return run([str(out / "ratio-static"), str(out / "ratio_cases.txt")])


def excel() -> subprocess.CompletedProcess[str]:
    """Build the XLL and its harness with mingw and run the harness under wine."""
    gcc = "x86_64-w64-mingw32-gcc"
    lib = capi(XLL_TARGET)
    out = ROOT / "target" / "xll"
    out.mkdir(parents=True, exist_ok=True)
    run(
        [
            gcc,
            *XLL_FLAGS,
            "-static-libgcc",
            "-shared",
            "excel-xll/src/xll.c",
            str(lib),
            *XLL_LIBS,
            "-o",
            str(out / "ricemath_uncertain.xll"),
        ]
    )
    run(
        [
            gcc,
            *XLL_FLAGS,
            "excel-xll/tests/harness.c",
            "excel-xll/tests/replay.c",
            str(lib),
            *XLL_LIBS,
            "-o",
            str(out / "harness.exe"),
        ]
    )
    run(["python3", "-I", "excel-xll/tools/gen_ratio.py", str(out / "ratio_cases.txt")])
    records = run(
        [
            "cargo",
            "run",
            "--offline",
            "--locked",
            "--quiet",
            "-p",
            "ricemath-uncertain-wasm",
            "--example",
            "core_results",
            "--",
            "--xll-records",
        ]
    )
    (out / "fixture_results.tsv").write_text(records.stdout)
    env = {
        "WINEPREFIX": str(out / "wine"),
        "WINEDEBUG": "-all",
        "WINEDLLOVERRIDES": "mscoree,mshtml=",
    }
    return run(
        [
            "wine",
            str(out / "harness.exe"),
            str(out / "ricemath_uncertain.xll"),
            str(out / "fixture_results.tsv"),
            "tests/fixtures",
            str(out / "ratio_cases.txt"),
        ],
        env,
    )


RUNNERS = {"Fortran": fortran, "MATLAB": matlab, "COBOL": cobol, "Excel": excel}


# One step runs the native test of any language, so no step is repeated per language.
def run_language(language: str) -> subprocess.CompletedProcess[str]:
    """Run the native ratio interval test of one language."""
    return RUNNERS[language]()


bdd.when(bdd.parsers.parse("the {language} ratio interval test runs"), target_fixture="run_result")(
    run_language
)


# Success of the native test proves the scenario for that language; the Excel run names its replay.
def passes(run_result: subprocess.CompletedProcess[str], language: str) -> None:
    """Require a passing run, and for Excel and COBOL the line that counts the ratio rows."""
    assert run_result.returncode == 0
    if language == "Excel":
        assert "XLL ratio replay: 413 rows, 0 differences" in run_result.stdout
    if language == "COBOL":
        assert "0 failures" in run_result.stdout


bdd.then(bdd.parsers.parse("the {language} test passes"))(passes)


# This step reads the user page of the language, not its code.
def read_page(language: str) -> str:
    """Return the text of the user page of one language."""
    return (ROOT / PAGES[language]).read_text()


bdd.when(bdd.parsers.parse("the page of {language} is read"), target_fixture="page")(read_page)


# The sentence about exact division is the same in the four pages.
def names_call(page: str, call: str) -> None:
    """Require the call name and the sentence about two exact numbers."""
    assert call in page
    assert "divide two exact numbers" in page


bdd.then(
    bdd.parsers.parse("the page names the {call} call and says to divide two exact numbers"),
)(names_call)


# The two shared pages are read together, because one scenario covers both.
def read_shared() -> dict[str, str]:
    """Return the text of the two shared pages."""
    return {name: (ROOT / name).read_text() for name in SHARED}


bdd.when("the shared pages are read", target_fixture="shared")(read_shared)


# Every language over the C library must show its call on each shared page.
def shows_each(shared: dict[str, str]) -> None:
    """Require the call of each language that has a directory in this checkout."""
    for name, text in shared.items():
        for call in CALLS:
            assert call in text, (name, call)
        for call in ("ratio_interval(", "Uncertain.ratioInterval", "Uncertain.RatioInterval"):
            assert call in text, (name, call)
        for lang in ("Fortran", "MATLAB", "COBOL", "Excel"):
            assert lang in text, (name, lang)
        assert "ratio_interval" in text, name
        assert "RATIO_INTERVAL" in text, name


bdd.then("each shared page shows the ratio interval call of each language")(shows_each)
