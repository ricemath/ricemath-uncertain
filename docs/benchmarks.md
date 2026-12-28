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

Machine: x86_64, 4 logical CPUs, features: scalar, avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.0 (0ef1bc386 2026-11-09)

Batch child kernels: scalar kernel = scalar; SIMD kernel = x86-64-v3 avx2.

| function | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
|---|---|---|---|---|---|---|
| mul_batch | f64 | 1000 | 10.129 | 34.084 | 32.843 | 1.038 |
| covariance_batch | f64 | 1000 | 4.512 | 14.446 | 17.587 | 0.821 |
| mul_batch | f32 | 1000 | 126.478 | 34.120 | 32.504 | 1.050 |
| covariance_batch | f32 | 1000 | 65.012 | 12.566 | 10.269 | 1.224 |
| mul_batch | f64 | 100000 | 17.091 | 50.794 | 51.160 | 0.993 |
| covariance_batch | f64 | 100000 | 9.605 | 26.773 | 24.827 | 1.078 |
| mul_batch | f32 | 100000 | 127.907 | 39.587 | 34.867 | 1.135 |
| covariance_batch | f32 | 100000 | 48.825 | 16.574 | 13.029 | 1.272 |

The SIMD kernel is slower than the scalar kernel for: covariance_batch f64 at 1000 lanes; mul_batch f64 at 100000 lanes.

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar operators bit for bit on every target. The libm functions remain scalar.

## Cause and result

Cause: the arithmetic of one lane is one to three operations, and the gather of the lane values from the `UncertainN` array and the scatter of the results cost much more. The AVX2 kernels were already compiled with `#[target_feature(enable = "avx2")]` and had no call in the loop, so the vector code could win only on the part that is not memory bound. The AVX2 kernel of `nominal_and_factors` did not win in any run, and the f64 kernels of `combine` and `covariance_step` gave 0.8 to 1.1 times the scalar time at 1000 lanes (noise of a shared machine). Those kernels are no longer dispatched: the batch function uses the scalar kernel. Their code stays only as a bit-exact test of the scalar kernel.

Kernels with an AVX2 path now: f32 `combine` and f32 `covariance_step`. Median of 5 runs at 1000 lanes, SIMD speed-up before and after: mul_batch f32 1.000 to 1.459; covariance_batch f32 1.218 to 1.561. For f64 both children now run the same scalar kernel (before: mul_batch 0.986, covariance_batch 1.103; median after: 0.994 and 1.037; the difference is the noise between the two processes). The table above is one run of the command at the top. The batch way is still slower than the plain per-element loop in the table because of the gather and scatter; this is not changed here.
