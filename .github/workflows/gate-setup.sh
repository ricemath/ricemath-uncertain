#!/usr/bin/env bash
# Provision CI before the offline gate. Keep downloads out of tools/gate.sh.
set -euo pipefail
sudo apt-get update
sudo apt-get install -y build-essential clang-tidy cppcheck gcc-aarch64-linux-gnu qemu-user python3-dev python3-pip perl libperl-critic-perl perltidy libtest2-suite-perl
rustup target add thumbv7em-none-eabihf aarch64-unknown-linux-gnu wasm32-unknown-unknown
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 maturin==1.16.0 pytest==9.2.0
export PATH="$HOME/.local/bin:$(go env GOPATH)/bin:$PATH"
printf '%s\n' "$HOME/.local/bin" "$(go env GOPATH)/bin" >> "$GITHUB_PATH"
export GOFLAGS='-p=2' GOMAXPROCS=2
nice -n 10 go install mvdan.cc/gofumpt@v0.8.0
nice -n 10 go install golang.org/x/tools/cmd/goimports@v0.31.0
nice -n 10 go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
nice -n 10 go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
