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
| mul_batch | f64 | 1000 | 4.293 | 26.976 | 30.114 | 0.896 |
| covariance_batch | f64 | 1000 | 2.975 | 12.224 | 16.060 | 0.761 |
| mul_batch | f32 | 1000 | 5.466 | 11.488 | 21.792 | 0.527 |
| covariance_batch | f32 | 1000 | 2.510 | 7.391 | 12.044 | 0.614 |
| mul_batch | f64 | 100000 | 14.785 | 42.813 | 44.074 | 0.971 |
| covariance_batch | f64 | 100000 | 5.823 | 16.456 | 21.207 | 0.776 |
| mul_batch | f32 | 100000 | 6.133 | 24.085 | 26.652 | 0.904 |
| covariance_batch | f32 | 100000 | 2.680 | 14.760 | 13.528 | 1.091 |

The SIMD kernel is slower than the scalar kernel for: mul_batch f64 at 1000 lanes; covariance_batch f64 at 1000 lanes; mul_batch f32 at 1000 lanes; covariance_batch f32 at 1000 lanes; mul_batch f64 at 100000 lanes; covariance_batch f64 at 100000 lanes; mul_batch f32 at 100000 lanes.

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar operators bit for bit on every target. The libm functions remain scalar.
