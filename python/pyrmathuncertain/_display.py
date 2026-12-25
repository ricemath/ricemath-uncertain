"""Notebook display and format letters for the value type (ctypes layer)."""

from __future__ import annotations

import re
from html import escape

from ._text import TextOptions, format_uncertain

_SPEC = re.compile(r"(?:\.([123])u?|u)?([SLPe]*)")
_STYLE = {"S": 2, "L": 3, "P": 1}


def parse_spec(spec: str) -> TextOptions:
    """Read a format text such as `.2uS`; raise ValueError when it is not known."""
    match = _SPEC.fullmatch(spec)
    if match is None:
        message = f"unknown format text for an uncertain value: {spec!r}"
        raise ValueError(message)
    letters = match.group(2)
    styles = {_STYLE[ch] for ch in letters if ch in _STYLE}
    if len(styles) > 1 or len(set(letters)) != len(letters):
        message = f"conflicting letters in format text: {spec!r}"
        raise ValueError(message)
    return TextOptions(
        digits=int(match.group(1) or 2),
        style=styles.pop() if styles else 0,
        exponent=2 if "e" in letters else 0,
    )


def format_spec(nominal: float, std_dev: float, spec: str) -> str:
    """Write a value and uncertainty with the letters of the package uncertainties."""
    return format_uncertain(nominal, std_dev, parse_spec(spec))


def repr_latex(nominal: float, std_dev: float) -> str:
    """Latex text in dollar signs for a notebook."""
    return f"${format_uncertain(nominal, std_dev, TextOptions(style=3))}$"


def repr_html(nominal: float, std_dev: float) -> str:
    """Html text, value plus-minus uncertainty, for a notebook."""
    return escape(format_uncertain(nominal, std_dev, TextOptions(style=1)))
