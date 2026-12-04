# Benchmarks of the batch API

Rerun:

```sh
cargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

To measure the default scalar build:

```sh
cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

SIMD timings require `--features simd`; without it both batch child processes report `scalar`.

Each lane k uses x = input(0, 1 + k / lanes, 0.1). For y, input(1, 2, 0.2) and input(2, 0.5, 0.05) are added, then scaled by 1 + 3 * k / lanes in separate operations. Both operands carry derivatives; N = 4.

The scalar loop uses the scalar multiplication operator or covariance method per lane. The batch ways use separate child processes, forcing the scalar kernel or allowing SIMD dispatch. Results are checked bit for bit before timing. Timings exclude allocation, validation, and process startup; each sample repeats the operation over preallocated output, with black_box on inputs and outputs. The median of 7 runs is reported in nanoseconds per lane. SIMD speed-up is batch scalar time divided by batch SIMD time.

Machine: x86_64, 2 logical CPUs, features: scalar, avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.0 (0ef1bc386 2026-11-09)

Batch child kernels: scalar kernel = scalar; SIMD kernel = x86-64-v3 avx2.

| function | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
|---|---|---|---|---|---|---|
| mul_batch | f64 | 1000 | 5.355 | 16.047 | 16.271 | 0.986 |
| covariance_batch | f64 | 1000 | 4.188 | 8.529 | 7.732 | 1.103 |
| mul_batch | f32 | 1000 | 8.931 | 11.090 | 11.086 | 1.000 |
| covariance_batch | f32 | 1000 | 2.381 | 7.008 | 5.754 | 1.218 |
| mul_batch | f64 | 100000 | 10.171 | 27.253 | 21.591 | 1.262 |
| covariance_batch | f64 | 100000 | 4.567 | 12.430 | 11.207 | 1.109 |
| mul_batch | f32 | 100000 | 5.889 | 13.966 | 13.885 | 1.006 |
| covariance_batch | f32 | 100000 | 2.437 | 8.294 | 6.514 | 1.273 |

The SIMD kernel is slower than the scalar kernel for: mul_batch f64 at 1000 lanes.

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar operators bit for bit on every target. The libm functions remain scalar.
