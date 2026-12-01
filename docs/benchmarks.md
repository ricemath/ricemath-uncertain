# Benchmarks of the batch API

Rerun:

```sh
cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

Each lane k uses x = input(0, 1 + k / lanes, 0.1). For y, input(1, 2, 0.2) and input(2, 0.5, 0.05) are added, then scaled by 1 + 3 * k / lanes in separate operations. Both operands carry derivatives; N = 4.

The scalar loop uses the scalar multiplication operator or covariance method per lane. The batch ways use separate child processes, forcing the scalar kernel or allowing SIMD dispatch. Results are checked bit for bit before timing. Timings exclude allocation, validation, and process startup; each sample repeats the operation over preallocated output, with black_box on inputs and outputs. The median of 7 runs is reported in nanoseconds per lane. SIMD speed-up is batch scalar time divided by batch SIMD time.

Machine: x86_64, 2 logical CPUs, features: scalar, avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.0 (0ef1bc386 2026-11-09)

Batch child kernels: scalar kernel = scalar; SIMD kernel = x86-64-v3 avx2.

| function | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
|---|---|---|---|---|---|---|
| mul_batch | f64 | 1000 | 4.131 | 17.109 | 16.702 | 1.024 |
| covariance_batch | f64 | 1000 | 2.726 | 8.788 | 8.035 | 1.094 |
| mul_batch | f32 | 1000 | 5.405 | 11.792 | 10.793 | 1.093 |
| covariance_batch | f32 | 1000 | 2.472 | 7.790 | 6.154 | 1.266 |
| mul_batch | f64 | 100000 | 8.724 | 32.970 | 24.801 | 1.329 |
| covariance_batch | f64 | 100000 | 5.282 | 13.543 | 11.709 | 1.157 |
| mul_batch | f32 | 100000 | 6.992 | 15.477 | 12.916 | 1.198 |
| covariance_batch | f32 | 100000 | 3.173 | 8.652 | 6.983 | 1.239 |

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar operators bit for bit on every target. The libm functions remain scalar.
