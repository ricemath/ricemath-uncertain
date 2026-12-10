# Contributing

The Go code is a port. Behaviour comes from the Rust crate and spec/ of this repository. A change starts there.

## Test

Run the tests in go/:

```sh
go test ./...
```

Run everything with `tools/gate.sh` in the repository root. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`. The settings of golangci-lint are in [.golangci.yml](.golangci.yml).

## Fixtures

The files in go/testdata/fixtures are copies of tests/fixtures. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-uncertain/issues.
