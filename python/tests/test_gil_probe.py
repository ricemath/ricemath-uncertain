"""The import of the package does not turn the GIL on."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

PROBE = Path(__file__).parent / "gil_probe.py"
sys.path.insert(0, str(PROBE.parent))
from gil_probe import compare  # noqa: E402


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is the same."""
    done = subprocess.run(
        [sys.executable, str(PROBE)], capture_output=True, text=True, check=True, timeout=30
    )
    state = json.loads(done.stdout.splitlines()[-1])
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare(state["before"], state["after"], free) == []
    if free:
        assert state == {"before": False, "after": False}


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then each fault is named."""
    assert compare(False, True, False)
    assert compare(True, True, True)
    assert compare(False, False, True) == []
