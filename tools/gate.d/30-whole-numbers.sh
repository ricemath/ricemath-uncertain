step "wasm checked whole numbers: exact bigint or inexact_integer"
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-uncertain-wasm
node --test wasm/tests/whole_numbers.mjs
