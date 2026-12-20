Will inspect the repository plan and cached Go toolchain before changing go/go.mod.
The intended change is only the toolchain directive; fixture code, APIs, and arithmetic stay unchanged.
Will run the focused Go checks and the declared project gate, reporting offline limitations accurately.
Project rules exclude Python/pytest additions for this task.
Cached go1.27.5 starts directly; automatic selection with GOSUMDB=off failed checksum verification. Changed only go/go.mod toolchain and will use the cached binary explicitly.
