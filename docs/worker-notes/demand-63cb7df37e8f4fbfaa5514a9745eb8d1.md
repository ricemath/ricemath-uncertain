I will review the Excel documentation task and the reported TypeScript line budget failure.
I will reduce only the authorized example and documentation tests while retaining their checks.
I will run the focused Excel tests and the project gate, and report the results.
Reviewed the existing example and seven documentation tests; the reported count includes the document. Reflowing prose saved 22 lines; next I will trim repetition and validate.
Condensed repeated documentation while retaining all sections and examples. Gate stops at the missing aarch64 Rust target; the offline wasm build succeeded, and I am checking the Excel-specific tests.
All seven document tests passed, including changed-output diagnostics. Full Excel Node tests, TypeScript, lint, formatting, metadata, manifest and build checks are running separately because the gate prerequisite is unavailable.
Finished: reduced task files from 452 to 391 lines without changing example output or tests. All 29 Excel tests, TypeScript, ESLint, Prettier, metadata, manifest and add-in build checks passed; full gate is blocked by the missing aarch64-unknown-linux-gnu Rust target.
