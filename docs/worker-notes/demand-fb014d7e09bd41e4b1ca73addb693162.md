Continue the retained language lint implementation and preserve the acceptance criteria.
Inspect repository rules and current lint tests, then repair package-safe runtime guards.
Run focused Rust tests, packaged-crate tests, and all-language lint; leave the full gate to the factory.
Record results and any remaining limitations here.
Inspection: retained tests guard tools/, but package failure reports tools/ present without lint.sh; checking package layout and gate integration next.
Fixed package detection: Cargo.toml.orig distinguishes unpacked crates whose tools/ contains only oracle fixtures. Checkout still requires lint.sh.
Focused checkout tests passed (6). Package archive created; running unpacked lint tests and all-language lint. Empty-HOME invocation needed explicit Rust toolchain cache paths.
