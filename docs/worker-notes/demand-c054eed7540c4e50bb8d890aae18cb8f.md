I will split language gaps into per-language files and preserve the exact gap pairs.
I will retain strict validation and test independent updates and conflict-free merges.
I will update the repository guidance and run focused checks; the factory runs the full gate.
Migrated 32 pairs with an exact set comparison; updated the checker and conflict instructions. Next: regression tests for isolated updates and merges.
Added Rust regressions for shrinking lists, file preservation, bad filenames, legacy input, and a temporary Git merge; fixing lint formatting before focused tests.
All six focused Rust tests passed, including the real temporary Git merge; checker and self-test pass for 79 functions across 13 languages. The basics check initially needed the gate's bibliography generation step; running that prerequisite and rechecking now.
Finished: all 32 original gap pairs preserved in seven language files; six Rust tests, focused Clippy, Ruff, formatting, checker/self-test, parts, bibliography, page, plain-word, basics, and lint checks passed. Full gate remains for the factory, as required; no language implementation or fixture changed.
