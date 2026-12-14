Plan: rewrite docs/c-api.md as a user page (sections per header function, examples run by a Rust test in capi/tests/page_examples.rs).
Patch tools/check_pages.py norm() to strip the rm_uncertain_ prefix so C headings match functions.md.
Update tests/sverif.rs D6.6 gap count (c-api now names every call).
Move maintainer text under ## Technical notes.
