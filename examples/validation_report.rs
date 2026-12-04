//! Writes the validation report: for each function and route of the committed oracle
//! fixtures, the number of cases, the largest relative error of `Uncertain` and the
//! tolerance of the fixture header.
//!
//! `cargo run --example validation_report -- docs/validation-report.json` writes the file;
//! without an argument the report goes to standard output. The gate regenerates it into
//! `target/` and compares it with the committed `docs/validation-report.json`. The exit code is
//! 1 when an error is above its tolerance or a U4 endpoint has a finite deviation.
//!
//! The comparison is that of `tests/replay_arith.rs` and `tests/replay_math.rs`: the
//! components are the nominal value, the standard deviation (correlated inputs from the
//! case covariance) and the derivatives (independent unit inputs). Error =
//! |actual - expected| / |expected|, or |actual - expected| when expected is 0. Route X
//! components named in `x_skip` are excluded and counted. U4 endpoints must give a NaN
//! deviation; route O compares their nominal value.
#![expect(
    clippy::cast_possible_truncation,
    clippy::expect_used,
    clippy::float_cmp,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::print_stderr,
    clippy::print_stdout,
    clippy::unwrap_used,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use core::fmt::Write as _;
use std::collections::BTreeMap;

use ricemath_uncertain::{Uncertain, correlated_values, erf, erfc, gamma};
use serde_json::Value;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const FIXTURES: [&str; 2] = ["arith", "math"];
const ROUTES: [&str; 2] = ["x", "o"];

/// Measurements of one function on one route.
struct Stats {
    cases: usize,
    endpoints: usize,
    skipped: usize,
    failures: usize,
    max: f64,
    worst: Option<u64>,
    tolerance: f64,
}

impl Stats {
    fn new(tolerance: f64) -> Self {
        Self {
            cases: 0,
            endpoints: 0,
            skipped: 0,
            failures: 0,
            max: 0.0,
            worst: None,
            tolerance,
        }
    }

    fn check(&mut self, actual: f64, expected: &Value, case: u64) {
        let expected: f64 = expected.as_str().unwrap().parse().unwrap();
        if !expected.is_finite() {
            let same = if expected.is_nan() {
                actual.is_nan()
            } else {
                actual == expected
            };
            if !same {
                self.failures += 1;
            }
            return;
        }
        let scale = if expected == 0.0 { 1.0 } else { expected.abs() };
        let error = (actual - expected).abs() / scale;
        if !(actual.is_finite() && error <= self.tolerance) {
            self.failures += 1;
        }
        if error > self.max {
            self.max = error;
            self.worst = Some(case);
        }
    }
}

type Report = BTreeMap<(&'static str, String, &'static str), Stats>;

fn read_json(path: &str) -> Value {
    let text = std::fs::read_to_string(format!("{ROOT}/{path}")).expect("committed file");
    serde_json::from_str(&text).unwrap()
}

fn read_fixture(fixture: &str, route: &str) -> (Value, Vec<Value>) {
    let path = format!("{ROOT}/tests/fixtures/{fixture}_{route}.jsonl");
    let text = std::fs::read_to_string(path).expect("committed oracle fixture");
    let mut lines = text.lines().map(|line| serde_json::from_str(line).unwrap());
    let header = lines.next().expect("fixture header");
    (header, lines.collect())
}

fn floats(value: &Value) -> Vec<f64> {
    let values = value.as_array().unwrap().iter();
    values.map(|v| v.as_f64().unwrap()).collect()
}

fn unary(op: &str, a: &Uncertain) -> Option<Uncertain> {
    Some(match op {
        "neg" => -a.clone(),
        "exp" => a.exp(),
        "exp2" => a.exp2(),
        "exp_m1" => a.exp_m1(),
        "ln" => a.ln(),
        "ln_1p" => a.ln_1p(),
        "log10" => a.log10(),
        "log2" => a.log2(),
        "sqrt" => a.sqrt(),
        "cbrt" => a.cbrt(),
        "sin" => a.sin(),
        "cos" => a.cos(),
        "tan" => a.tan(),
        "asin" => a.asin(),
        "acos" => a.acos(),
        "atan" => a.atan(),
        "sinh" => a.sinh(),
        "cosh" => a.cosh(),
        "tanh" => a.tanh(),
        "asinh" => a.asinh(),
        "acosh" => a.acosh(),
        "atanh" => a.atanh(),
        "abs" => a.abs(),
        "erf" => erf(a),
        "erfc" => erfc(a),
        "gamma" => gamma(a),
        _ => return None,
    })
}

fn evaluate(node: &Value, inputs: &[Uncertain]) -> Uncertain {
    if let Some(index) = node["input"].as_u64() {
        return inputs[index as usize].clone();
    }
    if let Some(constant) = node["constant"].as_f64() {
        return Uncertain::exact(constant);
    }
    let args = node["args"].as_array().unwrap();
    let op = node["op"].as_str().unwrap();
    let a = evaluate(&args[0], inputs);
    if let Some(value) = unary(op, &a) {
        return value;
    }
    let b = evaluate(&args[1], inputs);
    match op {
        "add" => a + b,
        "sub" => a - b,
        "mul" => a * b,
        "div" => a / b,
        "log" => a.log(b.nominal()),
        "powi" => a.powi(args[1]["constant"].as_i64().unwrap().try_into().unwrap()),
        "powf" => a.powf(b.nominal()),
        "pow" => a.pow(&b),
        "atan2" => a.atan2(&b),
        "hypot" => a.hypot(&b),
        op => panic!("unknown operation {op}"),
    }
}

/// The nominal inputs of a case and its result for inputs with the case covariance.
fn correlated_result(case: &Value) -> (Vec<f64>, Uncertain) {
    let nominals = floats(&case["nominals"]);
    let rows = case["covariance"].as_array().unwrap().iter();
    let covariance: Vec<_> = rows.map(floats).collect();
    let inputs = correlated_values(&nominals, &covariance).unwrap();
    let value = evaluate(&case["expression"], &inputs);
    (nominals, value)
}

/// Compares one regular case (not a U4 endpoint) on all its components.
fn compare(stats: &mut Stats, case: &Value, row: &Value, x_route: bool) {
    let id = case["id"].as_u64().unwrap();
    let skip = |name: &str| x_route && row["x_skip"].get(name).is_some();
    let (nominals, value) = correlated_result(case);
    stats.check(value.nominal(), &row["nominal"], id);
    if skip("std_dev") {
        stats.skipped += 1;
    } else {
        stats.check(value.std_dev(), &row["std_dev"], id);
    }
    let independent: Vec<_> = nominals
        .iter()
        .map(|&v| Uncertain::new(v, 1.0).unwrap())
        .collect();
    let partials = evaluate(&case["expression"], &independent);
    let derivatives: Vec<_> = partials.derivatives().collect();
    let expected = row["derivatives"].as_array().unwrap();
    for (index, (input, expected)) in independent.iter().zip(expected).enumerate() {
        if skip(&format!("d{index}")) {
            stats.skipped += 1;
            continue;
        }
        let key = input.derivatives().next().unwrap().0;
        let actual = derivatives
            .iter()
            .find(|(k, _)| *k == key)
            .map_or(0.0, |(_, d)| *d);
        stats.check(actual, expected, id);
    }
}

fn replay(fixture: &'static str, route: &'static str, report: &mut Report) {
    let cases = read_json(&format!("tools/oracle/cases_{fixture}.json"));
    let cases = cases["cases"].as_array().unwrap();
    let (header, rows) = read_fixture(fixture, route);
    assert_eq!(cases.len(), rows.len(), "{fixture} {route}: row count");
    for (case, row) in cases.iter().zip(&rows) {
        assert_eq!(case["id"], row["id"]);
        let function = case["function"]
            .as_str()
            .or_else(|| case["expression"]["op"].as_str())
            .unwrap()
            .to_owned();
        let tolerance = header["tolerance_rel_by_function"][&function]
            .as_f64()
            .unwrap_or_else(|| header["tolerance_rel"].as_f64().unwrap());
        let stats = report
            .entry((fixture, function, route))
            .or_insert_with(|| Stats::new(tolerance));
        stats.cases += 1;
        if case["undefined_derivative"] != true {
            compare(stats, case, row, route == "x");
            continue;
        }
        stats.endpoints += 1;
        let (_, value) = correlated_result(case);
        if !value.std_dev().is_nan() {
            stats.failures += 1;
        }
        if route == "o" {
            stats.check(
                value.nominal(),
                &row["nominal"],
                case["id"].as_u64().unwrap(),
            );
        }
    }
}

fn worst(case: Option<u64>) -> String {
    case.map_or_else(|| "null".to_owned(), |id| id.to_string())
}

fn render(report: &Report) -> String {
    let mut out = String::new();
    let w = &mut out;
    writeln!(w, "{{").unwrap();
    writeln!(w, "  \"generator\": \"examples/validation_report.rs\",").unwrap();
    let version = ricemath_uncertain::VERSION;
    writeln!(w, "  \"crate_version\": \"{version}\",").unwrap();
    writeln!(w, "  \"type\": \"Uncertain (f64, feature alloc)\",").unwrap();
    writeln!(w, "  \"routes\": {{\"x\": \"uncertainties 3.2.4, binary64\", \"o\": \"mpmath 1.3.0, 50 decimal digits\"}},").unwrap();
    writeln!(w, "  \"error\": \"abs(actual - expected) / abs(expected); abs(actual - expected) when expected is 0; largest over nominal, std_dev and derivatives\",").unwrap();
    writeln!(w, "  \"summary\": [").unwrap();
    let mut lines = Vec::new();
    for fixture in FIXTURES {
        for route in ROUTES {
            let entries = report
                .iter()
                .filter(|((f, _, r), _)| *f == fixture && *r == route);
            let (mut cases, mut endpoints, mut skipped, mut max) = (0, 0, 0, 0.0_f64);
            let mut at = (String::from("null"), String::from("null"));
            for ((_, function, _), s) in entries {
                cases += s.cases;
                endpoints += s.endpoints;
                skipped += s.skipped;
                if s.max > max {
                    max = s.max;
                    at = (format!("\"{function}\""), worst(s.worst));
                }
            }
            lines.push(format!(
                "    {{\"fixture\": \"{fixture}\", \"route\": \"{route}\", \"cases\": {cases}, \"u4_endpoints\": {endpoints}, \"skipped_components\": {skipped}, \"max_rel_error\": {max:e}, \"function\": {}, \"case\": {}}}",
                at.0, at.1
            ));
        }
    }
    writeln!(w, "{}", lines.join(",\n")).unwrap();
    writeln!(w, "  ],").unwrap();
    writeln!(w, "  \"functions\": [").unwrap();
    let lines: Vec<_> = report
        .iter()
        .map(|((fixture, function, route), s)| {
            format!(
                "    {{\"fixture\": \"{fixture}\", \"function\": \"{function}\", \"route\": \"{route}\", \"cases\": {}, \"u4_endpoints\": {}, \"skipped_components\": {}, \"max_rel_error\": {:e}, \"tolerance\": {:e}, \"case\": {}}}",
                s.cases,
                s.endpoints,
                s.skipped,
                s.max,
                s.tolerance,
                worst(s.worst)
            )
        })
        .collect();
    writeln!(w, "{}", lines.join(",\n")).unwrap();
    writeln!(w, "  ]").unwrap();
    writeln!(w, "}}").unwrap();
    out
}

fn main() {
    let mut report = Report::new();
    for fixture in FIXTURES {
        for route in ROUTES {
            replay(fixture, route, &mut report);
        }
    }
    let text = render(&report);
    match std::env::args().nth(1) {
        Some(path) => std::fs::write(&path, &text).expect("write the report"),
        None => print!("{text}"),
    }
    let failures: usize = report.values().map(|s| s.failures).sum();
    if failures > 0 {
        for ((fixture, function, route), s) in &report {
            if s.failures > 0 {
                eprintln!(
                    "{fixture} {function} route {route}: {} failures",
                    s.failures
                );
            }
        }
        std::process::exit(1);
    }
}
