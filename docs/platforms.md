# Platforms

## Release CI: how to run

The workflow `release-ci` (`.github/workflows/release-ci.yml`) runs only in two cases:

- A version tag `v*` is pushed.
- A person starts it by hand: `gh workflow run release-ci.yml --ref <branch>`, or the Actions
  page of the repository.

It does not run on a branch push or on a pull request. It publishes nothing. The local gate
`tools/gate.sh` stays the check of every change.

| Job | Runner | What it does |
|---|---|---|
| `gate` | `ubuntu-latest` | Runs `tools/gate.sh`. The last line must be `gate: green`. A gate step whose tool the runner lacks is SKIPPED. |
| `native` | `macos-latest` (Apple arm64) | `cargo test --release --locked --workspace` and the C smoke test |
| `native` | `windows-latest` (x86_64 MSVC) | The same tests; the C smoke test is compiled with `cl` |
| `native` | `ubuntu-24.04-arm` (Linux aarch64) | The same tests and the C smoke test |
| `emulated` | `ubuntu-latest` | `cross test` for `s390x-unknown-linux-gnu` (big-endian) |
| `emulated` | `ubuntu-latest` | `cross test` for `riscv64gc-unknown-linux-gnu` |

The `emulated` jobs use cross-rs, which runs the tests of the root crate under QEMU user
emulation inside its Docker images.

The C smoke test (`capi/tests/smoke.c`) is skipped when that file does not exist.

In a private repository, the runner minutes of the macOS, Windows and arm runners count
against the account.

The result table of each run is added to this page by hand after the run.
