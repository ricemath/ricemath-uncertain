//! Reproducible, dependency-free batch timings with process-local kernel selection.
use core::hint::black_box;
use ricemath_uncertain::{UncertainN, batch_kernel, covariance_batch, mul_batch};
use std::io::{self, Write};
use std::process::Command;
use std::time::Instant;

type Result<T> = core::result::Result<T, Box<dyn core::error::Error>>;
const RERUN: &str = "cargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"";
const SCALAR_RERUN: &str = "cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"";
const HEADER: &str = "| function | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |";

struct Row {
    function: &'static str,
    kind: &'static str,
    lanes: u32,
    nanos: f64,
}

fn measure(lanes: u32, quick: bool, mut operation: impl FnMut() -> Result<()>) -> Result<f64> {
    let repeats = (if quick { 10_000 } else { 1_000_000 } / lanes).max(1);
    let mut samples = Vec::new();
    operation()?;
    for _ in 0..if quick { 3 } else { 7 } {
        let start = Instant::now();
        for _ in 0..repeats {
            operation()?;
        }
        samples.push(start.elapsed().as_secs_f64() * 1e9 / f64::from(lanes) / f64::from(repeats));
    }
    samples.sort_by(f64::total_cmp);
    samples
        .get(samples.len() / 2)
        .copied()
        .ok_or_else(|| "no samples".into())
}

// Split into exactly representable pieces; all benchmark indices are below 300001.
fn lane_f32(value: u32) -> f32 {
    let low = u16::try_from(value & 0xffff).unwrap_or_default();
    let high = u16::try_from(value >> 16).unwrap_or_default();
    f32::from(high) * 65536.0 + f32::from(low)
}

macro_rules! suite {
    ($module:ident, $t:ty, $convert:expr) => {
        mod $module {
            use super::*;
            type U = UncertainN<$t, 4>;
            fn multiply(a: &[U], b: &[U], out: &mut [U], batch: bool) -> Result<()> {
                if batch {
                    mul_batch(black_box(a), black_box(b), black_box(&mut *out))?;
                } else {
                    for ((x, y), dst) in black_box(a).iter().zip(black_box(b)).zip(&mut *out) {
                        *dst = *x * *y;
                    }
                }
                black_box(out);
                Ok(())
            }
            fn covariance(a: &[U], b: &[U], out: &mut [$t], batch: bool) -> Result<()> {
                if batch {
                    covariance_batch(black_box(a), black_box(b), black_box(&mut *out))?;
                } else {
                    for ((x, y), dst) in black_box(a).iter().zip(black_box(b)).zip(&mut *out) {
                        *dst = x.covariance(y);
                    }
                }
                black_box(out);
                Ok(())
            }
            fn validate(a: &[U], b: &[U], products: &[U], covariances: &[$t]) -> Result<()> {
                for (k, ((x, y), got)) in a.iter().zip(b).zip(products).enumerate() {
                    let expected = *x * *y;
                    let same = got.nominal().to_bits() == expected.nominal().to_bits()
                        && got
                            .derivatives()
                            .iter()
                            .zip(expected.derivatives())
                            .all(|(p, q)| p.to_bits() == q.to_bits())
                        && got.variance().to_bits() == expected.variance().to_bits()
                        && format!("{got:?}") == format!("{expected:?}");
                    if !same {
                        return Err(format!("mul_batch {} lane {k} differs", stringify!($t)).into());
                    }
                }
                for (k, ((x, y), got)) in a.iter().zip(b).zip(covariances).enumerate() {
                    if got.to_bits() != x.covariance(y).to_bits() {
                        return Err(format!(
                            "covariance_batch {} lane {k} differs",
                            stringify!($t)
                        )
                        .into());
                    }
                }
                Ok(())
            }
            pub(super) fn run(lanes: u32, quick: bool, batch: bool) -> Result<Vec<Row>> {
                let mut a = Vec::new();
                let mut b = Vec::new();
                for k in 0..lanes {
                    let ratio = $convert(k) / $convert(lanes);
                    a.push(U::input(0, 1.0 + ratio, 0.1).ok_or("invalid x")?);
                    let y1 = U::input(1, 2.0, 0.2).ok_or("invalid y1")?;
                    let y2 = U::input(2, 0.5, 0.05).ok_or("invalid y2")?;
                    let sum = y1 + y2;
                    let scale = 1.0 + $convert(3 * k) / $convert(lanes);
                    b.push(sum * scale);
                }
                let mut products = vec![U::exact(0.0); a.len()];
                let mut covariances = vec![0.0; a.len()];
                multiply(&a, &b, &mut products, batch)?;
                covariance(&a, &b, &mut covariances, batch)?;
                validate(&a, &b, &products, &covariances)?;
                let multiply_ns = measure(lanes, quick, || multiply(&a, &b, &mut products, batch))?;
                let covariance_ns =
                    measure(lanes, quick, || covariance(&a, &b, &mut covariances, batch))?;
                Ok(vec![
                    Row {
                        function: "mul_batch",
                        kind: stringify!($t),
                        lanes,
                        nanos: multiply_ns,
                    },
                    Row {
                        function: "covariance_batch",
                        kind: stringify!($t),
                        lanes,
                        nanos: covariance_ns,
                    },
                ])
            }
        }
    };
}
suite!(bench_f64, f64, f64::from);
suite!(bench_f32, f32, lane_f32);

fn run(quick: bool, batch: bool) -> Result<Vec<Row>> {
    let mut rows = Vec::new();
    for lanes in if quick {
        [100, 1_000]
    } else {
        [1_000, 100_000]
    } {
        rows.extend(bench_f64::run(lanes, quick, batch)?);
        rows.extend(bench_f32::run(lanes, quick, batch)?);
    }
    Ok(rows)
}

fn child(quick: bool, scalar: bool) -> Result<(String, Vec<f64>)> {
    let mut command = Command::new(std::env::current_exe()?);
    command.arg("--child");
    if quick {
        command.arg("--quick");
    }
    if scalar {
        command.env("RICEMATH_UNCERTAIN_BATCH_KERNEL", "scalar");
    } else {
        command.env_remove("RICEMATH_UNCERTAIN_BATCH_KERNEL");
    }
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!(
            "benchmark child failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let text = String::from_utf8(output.stdout)?;
    let mut lines = text.lines();
    let kernel = lines.next().ok_or("missing child kernel")?.to_owned();
    let values = lines
        .map(str::parse)
        .collect::<core::result::Result<Vec<f64>, _>>()?;
    if values.len() != 8 || values.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return Err("invalid child measurements".into());
    }
    Ok((kernel, values))
}

fn features() -> Vec<&'static str> {
    let features = [
        ("scalar", true),
        #[cfg(target_arch = "x86_64")]
        ("avx2", std::is_x86_feature_detected!("avx2")),
        #[cfg(target_arch = "x86_64")]
        ("fma", std::is_x86_feature_detected!("fma")),
        #[cfg(target_arch = "aarch64")]
        ("neon", std::arch::is_aarch64_feature_detected!("neon")),
    ];
    features
        .into_iter()
        .filter_map(|(name, supported)| supported.then_some(name))
        .collect()
}

fn document(quick: bool, note: &str) -> Result<String> {
    use core::fmt::Write as _;
    let rows = run(quick, false)?;
    let (scalar_kernel, scalar) = child(quick, true)?;
    let (simd_kernel, simd) = child(quick, false)?;
    let mut doc = format!("# Benchmarks of the batch API\n\nRerun:\n\n```sh\n{RERUN}\n```\n\n");
    write!(
        doc,
        "To measure the default scalar build:\n\n```sh\n{SCALAR_RERUN}\n```\n\n"
    )?;
    doc.push_str("SIMD timings require `--features simd`; without it both batch child processes report `scalar`.\n\n");
    doc.push_str("Each lane k uses x = input(0, 1 + k / lanes, 0.1). For y, input(1, 2, 0.2) and input(2, 0.5, 0.05) are added, then scaled by 1 + 3 * k / lanes in separate operations. Both operands carry derivatives; N = 4.\n\n");
    writeln!(
        doc,
        "The scalar loop uses the scalar multiplication operator or covariance method per lane. The batch ways use separate child processes, forcing the scalar kernel or allowing SIMD dispatch. Results are checked bit for bit before timing. Timings exclude allocation, validation, and process startup; each sample repeats the operation over preallocated output, with black_box on inputs and outputs. The median of {} runs is reported in nanoseconds per lane. SIMD speed-up is batch scalar time divided by batch SIMD time.\n",
        if quick { 3 } else { 7 }
    )?;
    writeln!(
        doc,
        "Machine: {}, {} logical CPUs, features: {}, kernel: {}, {}\n",
        std::env::consts::ARCH,
        std::thread::available_parallelism()?,
        features().join(", "),
        batch_kernel(),
        note.replace(['\n', '\r'], " ")
    )?;
    writeln!(
        doc,
        "Batch child kernels: scalar kernel = {scalar_kernel}; SIMD kernel = {simd_kernel}.\n\n{HEADER}\n|---|---|---|---|---|---|---|"
    )?;
    let mut slower = Vec::new();
    for ((row, scalar), simd) in rows.iter().zip(scalar).zip(simd) {
        writeln!(
            doc,
            "| {} | {} | {} | {:.3} | {scalar:.3} | {simd:.3} | {:.3} |",
            row.function,
            row.kind,
            row.lanes,
            row.nanos,
            scalar / simd
        )?;
        if simd > scalar {
            slower.push(format!(
                "{} {} at {} lanes",
                row.function, row.kind, row.lanes
            ));
        }
    }
    if !slower.is_empty() {
        writeln!(
            doc,
            "\nThe SIMD kernel is slower than the scalar kernel for: {}.",
            slower.join("; ")
        )?;
    }
    if simd_kernel == "scalar" {
        doc.push_str("\nNo SIMD kernel is available on this target; the SIMD column measures scalar fallback.\n");
    }
    doc.push_str("\nNumbers vary per machine; the gate does not compare them. Every batch result equals the scalar operators bit for bit on every target. The libm functions remain scalar.\n");
    Ok(doc)
}

fn main() -> Result<()> {
    let mut quick = false;
    let mut is_child = false;
    let mut path = None;
    let mut note = String::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--quick" => quick = true,
            "--child" => is_child = true,
            "--write" => path = Some(args.next().ok_or("--write needs a path")?),
            "--note" => note = args.next().ok_or("--note needs text")?,
            "--bench" => {}
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    let mut stdout = io::stdout().lock();
    if is_child {
        writeln!(stdout, "{}", batch_kernel())?;
        for row in run(quick, true)? {
            writeln!(stdout, "{}", row.nanos)?;
        }
    } else {
        let doc = document(quick, &note)?;
        if let Some(path) = path {
            std::fs::write(path, &doc)?;
        }
        writeln!(stdout, "{doc}")?;
    }
    Ok(())
}
