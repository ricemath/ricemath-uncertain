# Methods of src/batch.rs

## batch_kernel

Returns the name of the batch kernel in use: `"x86-64-v3 avx2"`, `"aarch64 neon"` or `"scalar"`. With the feature `simd` the name comes from the kernel module of the build target; without it the answer is `"scalar"`. There is no equation, no input and no unit. The name does not change any result: every kernel gives the bits of the scalar form. It has no error. The source is the definition in the code; no outside work is needed.
