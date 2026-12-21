Plan: try removing each lint expect; keep ones whose fix would change bits/layout; update baseline.
core.rs split into 4 tests ok; properties.rs stays (f32/f64 macro cast)
removed core.rs (split into 4 tests) and replay_math.rs exceptions; others stay (clippy still fires). running gate
