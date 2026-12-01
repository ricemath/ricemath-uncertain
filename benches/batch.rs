//! Reproducible, dependency-free batch timings with process-local kernel selection.
use core::hint::black_box;
use ricemath_uncertain::{UncertainN, batch_kernel, covariance_batch, mul_batch};
use std::io::{self, Write};
use std::process::Command;
use std::time::Instant;

type Result<T> = std::result::Result<T, Box<dyn core::error::Error>>;
const RERUN: &str = "cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"";
const HEADER: &str = "| function | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |";

struct Row {
    function: &static
