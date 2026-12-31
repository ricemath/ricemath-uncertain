"""The description file for assistants is in the package and equals its source in docs/."""

import json
from importlib import resources
from pathlib import Path


def test_assistant_json_in_package() -> None:
    """Given the package, assistant.json opens and equals docs/assistant/functions.json."""
    packaged = resources.files("pyrmathuncertain").joinpath("assistant.json").read_bytes()
    assert packaged == Path("docs/assistant/functions.json").read_bytes()
    data = json.loads(packaged)
    assert data["library"] == "pyrmathuncertain"
    assert data["functions"]
