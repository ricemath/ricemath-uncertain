I will port src/math.rs into the existing generic Ada library.
I will first read the project rules and existing replay helpers, then write tests before implementation.
I will preserve Rust checks and operation order and use Ada elementary functions.
I will run focused Ada tests and tools/gate.sh and record the results here.
Read Rust scalar derivatives, Go equivalents, and existing Ada scalar probe/replay. Math has no error records; undefined derivatives use NaN. Next: tests and generic Math package.
