I will inspect the declared plan and the retained lint refactor before changing code.
I will resolve the reported Ada scope changes while preserving the authorized Rust/C/wasm work.
I will verify exception counts, unchanged fixtures and public API, then run the project gate.
Ada matches b02251f8 already. Removed broad test exceptions; split MC seed tests, extracted replay checks, and isolated the necessary f32 rounding cast. Clippy is guiding the remaining fixes.
