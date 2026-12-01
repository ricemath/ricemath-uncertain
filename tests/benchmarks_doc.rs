//! Format contract for the generated benchmark report; no timing assertions.

#[test]
fn benchmark_document_has_all_measurements() {
    let doc = include_str!("../docs/benchmarks.md");
    assert!(doc.starts_with("# Benchmarks of the batch API\n"));
    assert!(doc.contains("cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\""));
    assert!(doc.lines().any(|line| line.starts_with("Machine: ")));
    assert!(doc.contains("| function | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |"));
    let rows: Vec<_> = doc
        .lines()
        .filter(|line| {
            line.starts_with('|') && !line.starts_with("| function |") && !line.starts_with("|---")
        })
        .collect();
    assert_eq!(rows.len(), 8);
    for function in ["mul_batch", "covariance_batch"] {
        for kind in ["f64", "f32"] {
            for lanes in ["1000", "100000"] {
                let prefix = format!("| {function} | {kind} | {lanes} |");
                let matching: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matching.len(), 1, "{prefix}");
                let fields: Vec<_> = matching[0].split('|').map(str::trim).collect();
                assert_eq!(fields.len(), 9);
                for field in &fields[4..8] {
                    let value: f64 = field.parse().expect("numeric measurement");
                    assert!(value.is_finite() && value > 0.0, "{prefix}: {field}");
                }
            }
        }
    }
}

#[test]
fn benchmark_harness_covers_both_operations_and_kernel_override() {
    let source = include_str!("../benches/batch.rs");
    for name in [
        "mul_batch",
        "covariance_batch",
        "RICEMATH_UNCERTAIN_BATCH_KERNEL",
    ] {
        assert!(source.contains(name), "missing {name}");
    }
}
