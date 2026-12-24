#!/usr/bin/env bash
# Provision CI before the offline gate. Keep downloads out of tools/gate.sh.
set -euo pipefail
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  build-essential clang-tidy cppcheck gcc-aarch64-linux-gnu qemu-user \
  python3-dev python3-pip python3-venv perl libperl-critic-perl \
  libtest2-suite-perl cpanminus octave liboctave-dev \
  gcc-mingw-w64-x86-64 wine wine64 gnucobol3 gfortran r-base r-cran-testthat openjdk-25-jdk-headless dotnet-sdk-10.0
# fpm (Fortran package manager) release binary; the gate finds it in $HOME/.local/rlang/bin.
mkdir -p "$HOME/.local/rlang/bin"
curl -fsSL -o "$HOME/.local/rlang/bin/fpm" https://github.com/fortran-lang/fpm/releases/download/v0.12.0/fpm-0.12.0-linux-x86_64
chmod +x "$HOME/.local/rlang/bin/fpm"
rustup target add thumbv7em-none-eabihf aarch64-unknown-linux-gnu wasm32-unknown-unknown x86_64-pc-windows-gnu
# The Excel lint config loads these modules from this shared directory.
JS_TOOLS="$HOME/.local/share/ricemath-js-tools"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund \
  typescript@5.9.3 @types/node@22.20.7 eslint@9.39.5 \
  typescript-eslint@8.74.0 prettier@3.10.1
python3 -m pip install --user --break-system-packages ruff==0.17.6 maturin==1.16.0 pytest==9.2.0 miss_hit==0.9.44
export PATH="$HOME/perl5/bin:$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$(go env GOPATH)/bin:$PATH"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
printf '%s\n' "$HOME/perl5/bin" "$JS_TOOLS/node_modules/.bin" "$HOME/.local/bin" "$(go env GOPATH)/bin" >> "$GITHUB_PATH"
cpanm --local-lib "$HOME/perl5" --notest Perl::Tidy@20260826
export GOFLAGS='-p=2' GOMAXPROCS=2
nice -n 10 go install mvdan.cc/gofumpt@v0.8.0
nice -n 10 go install golang.org/x/tools/cmd/goimports@v0.31.0
nice -n 10 go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
nice -n 10 go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# Fetch both lockfiles. The root lock covers every workspace member and target.
cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
