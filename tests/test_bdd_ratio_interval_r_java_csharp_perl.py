"""Acceptance checks for the ratio interval in R, Java, C# and Perl."""

import os
import subprocess
from importlib import import_module
from pathlib import Path

# The Python test plugin is required at runtime, outside the Rust-only gate.
bdd = import_module("pytest_bdd")

ROOT = Path(__file__).resolve().parents[1]
LIB = ROOT / "target" / "release" / "libricemath_uncertain_capi.so"
bdd.scenarios("features/ratio_interval_r_java_csharp_perl.feature")

# Each language runs its own native test, which replays tests/fixtures/ratio.json and checks the
# absent limit and the shared input; the pages are read from the files below.
PAGES = {"R": "r/README.md", "Java": "java/README.md", "C#": "csharp/README.md",
         "Perl": "docs/perl.md"}


# Existing targets: the test of each language is in its own folder.
def targets() -> None:
    """Check that the test files belong to this checkout."""
    for name in (
        "r/tests/testthat/test-ratio.R",
        "java/src/test/java/com/ricemath/uncertain/RatioTest.java",
        "csharp/tests/Program.cs",
        "perl/t/18-ratio.t",
        "tests/fixtures/ratio.json",
    ):
        assert (ROOT / name).is_file(), name


bdd.given("the ratio interval acceptance targets")(targets)


# One step runs the native test of any language, so no step is repeated per language.
def run_language(language: str) -> subprocess.CompletedProcess[str]:
    """Run the native ratio interval test of one language."""
    env = os.environ | {
        "RICEMATH_REPO_ROOT": str(ROOT),
        "RICEMATH_REPO": str(ROOT),
        "RICEMATH_UNCERTAIN_LIB": str(LIB),
        "R_LIBS": str(ROOT / "target" / "r" / "lib"),
    }
    # Java reads its two properties from this variable, so every command below is a literal list.
    env["JAVA_TOOL_OPTIONS"] = f"-Dricemath.repo={ROOT} -Dricemath.uncertain.lib={LIB}"
    if language == "R":
        return subprocess.run(
            ["/usr/bin/env", "Rscript", "testthat.R"],
            cwd=ROOT / "r" / "tests", env=env, capture_output=True, text=True, timeout=60,
            check=False,
        )
    if language == "Java":
        return subprocess.run(
            ["/usr/bin/env", "java", "--enable-native-access=ALL-UNNAMED", "-cp",
             "target/java-ratio/main:target/java-ratio/test", "com.ricemath.uncertain.RatioTest"],
            cwd=ROOT, env=env, capture_output=True, text=True, timeout=60, check=False,
        )
    if language == "C#":
        return subprocess.run(
            ["/usr/bin/env", "dotnet",
             "target/csharp/bin/RiceMath.Uncertain.Tests/Release/net10.0/RiceMath.Uncertain.Tests.dll"],
            cwd=ROOT, env=env, capture_output=True, text=True, timeout=60, check=False,
        )
    return subprocess.run(
        ["/usr/bin/env", "prove", "-I", "perl/lib", "perl/t/18-ratio.t"],
        cwd=ROOT, env=env, capture_output=True, text=True, timeout=60, check=False,
    )


bdd.when(bdd.parsers.parse("the {language} ratio interval test runs"),
         target_fixture="run")(run_language)


# Success of the native test proves the scenario for that language.
def passes(run: subprocess.CompletedProcess[str]) -> None:
    """Require a passing run."""
    assert run.returncode == 0, run.stdout + run.stderr


bdd.then(bdd.parsers.parse("the {language} test passes"))(passes)


# This step reads the user page of the language, not its code.
def read_page(language: str) -> str:
    """Return the text of the user page of one language."""
    return (ROOT / PAGES[language]).read_text()


bdd.when(
    bdd.parsers.parse("the page of {language} is read"), target_fixture="page",
)(read_page)


# The sentence about exact division is the same in the four pages.
def names_call(page: str, call: str) -> None:
    """Require the call name and the sentence about two exact numbers."""
    assert call in page
    assert "divide two exact numbers" in page


bdd.then(
    bdd.parsers.parse("the page names the {call} call and says to divide two exact numbers"),
)(names_call)
