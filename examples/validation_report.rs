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
use core::error::Error;
use core::fmt::Write as _;
use std::collections::BTreeMap;
use std::io::Write as _;

use ricemath_uncertain::{Uncertain, correlated_values, erf, erfc, gamma};
use serde_json::Value;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const FIXTURES: [&str; 2] = ["arith", "math"];
const ROUTES: [&str; 2] = ["x", "o"];

type Outcome<T> = Result<T, Box<dyn Error>>;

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

    fn check(&mut self, actual: f64, expected: &Value, case: u64) -> Outcome<()> {
        let expected: f64 = expected.as_str().ok_or("expected string")?.parse()?;
        if !expected.is_finite() {
            let same = if expected.is_nan() {
                actual.is_nan()
            } else {
                // Only infinities reach here, where equal values have equal bits.
                actual.to_bits() == expected.to_bits()
            };
            if !same {
                self.failures += 1;
            }
            return Ok(());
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
        Ok(())
    }
}

type Report = BTreeMap<(&'static str, String, &'static str), Stats>;

fn read_json(path: &str) -> Outcome<Value> {
    let text = std::fs::read_to_string(format!("{ROOT}/{path}"))?;
    Ok(serde_json::from_str(&text)?)
}

fn read_fixture(fixture: &str, route: &str) -> Outcome<(Value, Vec<Value>)> {
    let path = format!("{ROOT}/tests/fixtures/{fixture}_{route}.jsonl");
    let text = std::fs::read_to_string(path)?;
    let mut lines = text.lines().map(serde_json::from_str::<Value>);
    let header = lines.next().ok_or("fixture header")??;
    Ok((header, lines.collect::<Result<_, _>>()?))
}

fn array(value: &Value) -> Outcome<&[Value]> {
    Ok(value.as_array().ok_or("expected array")?)
}

fn integer(value: &Value) -> Outcome<u64> {
    Ok(value.as_u64().ok_or("expected unsigned integer")?)
}

fn floats(value: &Value) -> Outcome<Vec<f64>> {
    let values = array(value)?.iter();
    let floats = values.map(|v| v.as_f64().ok_or("expected number"));
    Ok(floats.collect::<Result<_, _>>()?)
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

fn evaluate(node: &Value, inputs: &[Uncertain]) -> Outcome<Uncertain> {
    if let Some(index) = node["input"].as_u64() {
        let input = inputs.get(usize::try_from(index)?);
        return Ok(input.ok_or("input index out of range")?.clone());
    }
    if let Some(constant) = node["constant"].as_f64() {
        return Ok(Uncertain::exact(constant));
    }
    let args = array(&node["args"])?;
    let op = node["op"].as_str().ok_or("operation name")?;
    let a = evaluate(args.first().ok_or("first argument")?, inputs)?;
    if let Some(value) = unary(op, &a) {
        return Ok(value);
    }
    let second = args.get(1).ok_or("second argument")?;
    let b = evaluate(second, inputs)?;
    Ok(match op {
        "add" => a + b,
        "sub" => a - b,
        "mul" => a * b,
        "div" => a / b,
        "log" => a.log(b.nominal()),
        "powi" => a.powi(
            second["constant"]
                .as_i64()
                .ok_or("integer exponent")?
                .try_into()?,
        ),
        "powf" => a.powf(b.nominal()),
        "pow" => a.pow(&b),
        "atan2" => a.atan2(&b),
        "hypot" => a.hypot(&b),
        op => return Err(format!("unknown operation {op}").into()),
    })
}

/// The nominal inputs of a case and its result for inputs with the case covariance.
fn correlated_result(case: &Value) -> Outcome<(Vec<f64>, Uncertain)> {
    let nominals = floats(&case["nominals"])?;
    let rows = array(&case["covariance"])?.iter();
    let covariance = rows.map(floats).collect::<Outcome<Vec<_>>>()?;
    let inputs = correlated_values(&nominals, &covariance)
        .map_err(|error| format!("correlated inputs: {error:?}"))?;
    let value = evaluate(&case["expression"], &inputs)?;
    Ok((nominals, value))
}

/// Compares one regular case (not a U4 endpoint) on all its components.
fn compare(stats: &mut Stats, case: &Value, row: &Value, x_route: bool) -> Outcome<()> {
    let id = integer(&case["id"])?;
    let skip = |name: &str| x_route && row["x_skip"].get(name).is_some();
    let (nominals, value) = correlated_result(case)?;
    stats.check(value.nominal(), &row["nominal"], id)?;
    if skip("std_dev") {
        stats.skipped += 1;
    } else {
        stats.check(value.std_dev(), &row["std_dev"], id)?;
    }
    let independent: Vec<_> = nominals
        .iter()
        .map(|&v| Uncertain::new(v, 1.0).map_err(|e| format!("unit input: {e:?}")))
        .collect::<Result<_, _>>()?;
    let partials = evaluate(&case["expression"], &independent)?;
    let derivatives: Vec<_> = partials.derivatives().collect();
    let expected = array(&row["derivatives"])?;
    for (index, (input, expected)) in independent.iter().zip(expected).enumerate() {
        if skip(&format!("d{index}")) {
            stats.skipped += 1;
            continue;
        }
        let key = input.derivatives().next().ok_or("input derivative")?.0;
        let actual = derivatives
            .iter()
            .find(|(k, _)| *k == key)
            .map_or(0.0, |(_, d)| *d);
        stats.check(actual, expected, id)?;
    }
    Ok(())
}

fn replay(fixture: &'static str, route: &'static str, report: &mut Report) -> Outcome<()> {
    let cases = read_json(&format!("tools/oracle/cases_{fixture}.json"))?;
    let cases = array(cases.get("cases").ok_or("cases")?)?;
    let (header, rows) = read_fixture(fixture, route)?;
    assert_eq!(cases.len(), rows.len(), "{fixture} {route}: row count");
    for (case, row) in cases.iter().zip(&rows) {
        assert_eq!(case["id"], row["id"]);
        let function = case["function"]
            .as_str()
            .or_else(|| case.get("expression").and_then(|e| e.get("op")?.as_str()))
            .ok_or("function name")?
            .to_owned();
        let tolerance = header
            .get("tolerance_rel_by_function")
            .and_then(|t| t.get(&function)?.as_f64())
            .or_else(|| header.get("tolerance_rel").and_then(Value::as_f64))
            .ok_or("tolerance")?;
        let stats = report
            .entry((fixture, function, route))
            .or_insert_with(|| Stats::new(tolerance));
        stats.cases += 1;
        if case["undefined_derivative"] != true {
            compare(stats, case, row, route == "x")?;
            continue;
        }
        stats.endpoints += 1;
        let (_, value) = correlated_result(case)?;
        if !value.std_dev().is_nan() {
            stats.failures += 1;
        }
        if route == "o" {
            stats.check(value.nominal(), &row["nominal"], integer(&case["id"])?)?;
        }
    }
    Ok(())
}

fn worst(case: Option<u64>) -> String {
    case.map_or_else(|| "null".to_owned(), |id| id.to_string())
}

fn render(report: &Report) -> Outcome<String> {
    let mut out = String::new();
    let w = &mut out;
    writeln!(w, "{{")?;
    writeln!(w, "  \"generator\": \"examples/validation_report.rs\",")?;
    let version = ricemath_uncertain::VERSION;
    writeln!(w, "  \"crate_version\": \"{version}\",")?;
    writeln!(w, "  \"type\": \"Uncertain (f64, feature alloc)\",")?;
    writeln!(
        w,
        "  \"routes\": {{\"x\": \"uncertainties 3.2.4, binary64\", \"o\": \"mpmath 1.3.0, 50 decimal digits\"}},"
    )?;
    writeln!(
        w,
        "  \"error\": \"abs(actual - expected) / abs(expected); abs(actual - expected) when expected is 0; largest over nominal, std_dev and derivatives\","
    )?;
    writeln!(w, "  \"summary\": [")?;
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
    writeln!(w, "{}", lines.join(",\n"))?;
    writeln!(w, "  ],")?;
    writeln!(w, "  \"functions\": [")?;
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
    writeln!(w, "{}", lines.join(",\n"))?;
    writeln!(w, "  ]")?;
    writeln!(w, "}}")?;
    Ok(out)
}

fn main() -> Outcome<()> {
    let mut report = Report::new();
    for fixture in FIXTURES {
        for route in ROUTES {
            replay(fixture, route, &mut report)?;
        }
    }
    let text = render(&report)?;
    match std::env::args().nth(1) {
        Some(path) => std::fs::write(&path, &text)?,
        None => std::io::stdout().write_all(text.as_bytes())?,
    }
    let failures: usize = report.values().map(|s| s.failures).sum();
    if failures > 0 {
        for ((fixture, function, route), s) in &report {
            if s.failures > 0 {
                writeln!(
                    std::io::stderr(),
                    "{fixture} {function} route {route}: {} failures",
                    s.failures
                )?;
            }
        }
        std::process::exit(1);
    }
    Ok(())
}
