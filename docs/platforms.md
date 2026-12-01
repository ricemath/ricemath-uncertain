# Platforms

## Release CI: how to run

The workflow `release-ci` (`.github/workflows/release-ci.yml`) runs only in two cases:

- A version tag `v*` is pushed.
- A person starts it by hand: `gh workflow run release-ci.yml --ref <branch>`, or the Actions
  page of the repository.

It does not run on a branch push or on a pull request. It publishes nothing. The local gate
`tools/gate.sh` stays the check of every change.

The jobs:

- `gate` on `ubuntu-latest`: runs `tools/gate.sh`. The last line must be `gate: green`. A gate
  step whose tool the runner lacks is SKIPPED.
- `native` on three runners: `macos-latest` (Apple arm64), `windows-latest` (x86_64 MSVC) and
  `ubuntu-24.04-arm` (Linux aarch64). Each runs `cargo test --release --locked --workspace`
  and the C smoke test `capi/tests/smoke.c` (compiled with `cc`, on Windows with `cl`). The C
  smoke steps are skipped when that file does not exist.
- `emulated` on `ubuntu-latest`: `cross test` for `s390x-unknown-linux-gnu` (big-endian) and
  `riscv64gc-unknown-linux-gnu`. cross-rs runs the tests of the root crate under QEMU user
  emulation inside its Docker images.

In a private repository, the runner minutes of the macOS, Windows and arm runners count
against the account.

The result table of each run is added to this page by hand after the run.
