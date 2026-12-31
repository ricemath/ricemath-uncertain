Plan: add tools/check_assistant.py (given text), docs/assistant/functions.json + questions.tsv for the 10 public functions of pyrmathuncertain, gate step tools/gate.d/20-assistant.sh, changelog part, pyproject package data.
Why: the MCP server needs per-function text; examples must be run by the tool (--write), not typed.
- Building capi lib to run --write (offline cargo).
