step "checked whole-number constants and generated C declaration"
python3 -I tools/gen_header_i64.py --check
cargo test --offline $J --test whole_numbers
cargo test --offline $J --no-default-features --test whole_numbers
cargo test --offline $J -p ricemath-uncertain-capi --test whole_numbers
node --test wasm/tests/whole_numbers.mjs
