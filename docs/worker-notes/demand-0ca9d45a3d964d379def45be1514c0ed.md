Will inspect the repository plan and cached Go toolchain before changing go/go.mod.
The intended change is only the toolchain directive; fixture code, APIs, and arithmetic stay unchanged.
Will run the focused Go checks and the declared project gate, reporting offline limitations accurately.
Project rules exclude Python/pytest additions for this task.
Cached go1.27.5 starts directly; automatic selection with GOSUMDB=off failed checksum verification. Changed only go/go.mod toolchain and will use the cached binary explicitly.
Focused Go checks and gate are running with cached Go 1.27.5; govulncheck is not on PATH. Verified module differs only in the toolchain directive and fixture, lint baseline, APIs, and arithmetic match HEAD.
Go formatting and vet passed; golangci-lint failed because its Go 1.26 build cannot analyze Go 1.27.5. Separate go test is running; gate passed Rust clippy and lint checks and reached workspace tests.
