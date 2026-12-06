Previously missed: 56; killed: 55; equivalent: 0.

# Monte Carlo mutation audit

The task command omits `--features mc`: the module is excluded by the feature
gate in `src/lib.rs`, so its mutations cannot affect that run. These are
configuration misses, not equivalent mutations. The table accounts for all 56
candidates, including every MISSED result from that command. The completed
feature-disabled run reported 34 MISSED and 22 TIMEOUT results; none exercises
the Monte Carlo implementation.

The meaningful check uses cargo-mutants 27.1.0 with `--features mc`.
Both runs use `nice -n 10` and `-j 2`, as required by AGENTS.md.
Production code, fixtures, generators, and dependencies are unchanged.

| Location | Mutation | Reason for a miss without `mc` | With `mc` |
|---|---|---|---|
| `src/mc.rs:65:9` | `replace McResult::agrees_with -> bool with true` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:65:9` | `replace McResult::agrees_with -> bool with false` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:65:49` | `replace <= with > in McResult::agrees_with` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:65:27` | `replace - with + in McResult::agrees_with` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:65:27` | `replace - with / in McResult::agrees_with` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:65:60` | `replace * with + in McResult::agrees_with` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:65:60` | `replace * with / in McResult::agrees_with` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:116:5` | `replace monte_carlo -> McResult with Default::default()` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Unviable |
| `src/mc.rs:126:16` | `replace == with != in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:135:76` | `replace * with + in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:135:76` | `replace * with / in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:136:39` | `replace + with - in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:136:39` | `replace + with * in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:141:42` | `replace / with % in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:141:42` | `replace / with * in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:144:36` | `replace * with + in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:144:36` | `replace * with / in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:144:21` | `replace - with + in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:144:21` | `replace - with / in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:144:41` | `replace - with + in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:144:41` | `replace - with / in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:146:48` | `replace / with % in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:146:48` | `replace / with * in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:146:53` | `replace - with + in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:146:53` | `replace - with / in monte_carlo` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:155:5` | `replace rank -> usize with 0` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:155:5` | `replace rank -> usize with 1` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:155:33` | `replace * with + in rank` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:155:33` | `replace * with / in rank` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:156:39` | `replace - with + in rank` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:156:39` | `replace - with / in rank` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:182:9` | `replace Rng::next_u64 -> u64 with 0` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:182:9` | `replace Rng::next_u64 -> u64 with 1` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:184:22` | `replace << with >> in Rng::next_u64` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:185:14` | `replace ^= with |= in Rng::next_u64` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:185:14` | `replace ^= with &= in Rng::next_u64` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:186:14` | `replace ^= with |= in Rng::next_u64` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:186:14` | `replace ^= with &= in Rng::next_u64` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:187:14` | `replace ^= with |= in Rng::next_u64` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:187:14` | `replace ^= with &= in Rng::next_u64` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:188:14` | `replace ^= with |= in Rng::next_u64` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:188:14` | `replace ^= with &= in Rng::next_u64` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:189:14` | `replace ^= with |= in Rng::next_u64` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:189:14` | `replace ^= with &= in Rng::next_u64` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:196:9` | `replace Rng::uniform -> f64 with 0.0` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:196:9` | `replace Rng::uniform -> f64 with 1.0` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:196:9` | `replace Rng::uniform -> f64 with -1.0` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:196:46` | `replace / with % in Rng::uniform` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:196:46` | `replace / with * in Rng::uniform` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:196:34` | `replace + with - in Rng::uniform` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:196:34` | `replace + with * in Rng::uniform` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:196:27` | `replace >> with << in Rng::uniform` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:196:54` | `replace << with >> in Rng::uniform` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:200:9` | `replace Rng::normal -> f64 with 0.0` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:200:9` | `replace Rng::normal -> f64 with 1.0` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |
| `src/mc.rs:200:9` | `replace Rng::normal -> f64 with -1.0` | `src/lib.rs` excludes the Monte Carlo module without feature `mc`. | Caught |

The completed enabled run reports **55 caught, 1 unviable, 0 missed and
0 timeouts**. There are no equivalent mutants. The 55 count describes the
resulting suite, which includes existing regression coverage; it does not claim
that all 55 first became detectable in this row.

The remaining candidate replaces `monte_carlo` with `Default::default()`;
`McResult` has no `Default` implementation, so enabling `mc` rejects that
candidate at compilation. It is neither a surviving nor an equivalent mutant.
Thus all 56 original candidates are accounted for without changing production
code. No production defect was found during this audit.

New tests in `tests/mutants_6_mc.rs` use exact signed sample summaries,
inclusive tolerance boundaries and deterministic inputs with distinct signs.
New private tests in `src/mc.rs` use an exactly countable sparse-bit transition,
the first uniform bins, and explicit cached-normal state consumption.
Existing nearest-rank boundary tests and seeded-stream tests remain in place.
The expected numbers in the new tests follow from exact integer or binary
arithmetic; no sampled output was captured as a new reference.

Verification commands (offline):

```sh
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-uncertain -f src/mc.rs --no-shuffle -j 2 -o target/mutants-mc
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-uncertain -f src/mc.rs --features mc --no-shuffle -j 2 --cargo-test-arg=--lib --cargo-test-arg=--test=mutants_6_mc -o target/mutants-mc-focused
nice -n 10 tools/gate.sh
```

The focused mutation check selects the library tests and the new integration
file; the gate separately exercises all existing callers and feature modes.

Gate validation reached the XLL Wine harness after all preceding stages passed,
but Wine failed to create its server directory under read-only `/run/user/1000`.
Setting `XDG_RUNTIME_DIR` and `TMPDIR` to a writable directory under `target/`
did not change that path. The full gate therefore did not reach `GATE GREEN`;
the XLL Wine harness remains unverified in this environment. An unchanged gate
retry was stopped after the direct harness retry confirmed the same blocker.
