Plan: add the perl/ dist (6 files), Perl steps in tools/gate.sh, one AGENTS.md item.
Done: all files written. The gate has no `GATE GREEN` line; it ends with `gate: green`, so the Perl steps go before that printf.
Not run: prove, podchecker, bash -n and tools/gate.sh were refused by the permission layer; they remain unverified.
