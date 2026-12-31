step "assistant descriptions and word search"
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-uncertain-capi
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNCERTAIN_LIB="$PWD/target/release/libricemath_uncertain_capi.so" python3 -I tools/check_assistant.py pyrmathuncertain --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNCERTAIN_LIB="$PWD/target/release/libricemath_uncertain_capi.so" python3 -I tools/check_assistant.py pyrmathuncertain
