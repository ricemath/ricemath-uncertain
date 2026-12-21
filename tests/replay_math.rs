//! Replay both committed math routes, including singular endpoint contracts.
#![cfg(feature = "alloc")]
use serde_json::Value;
const CASES: &str = include_str!("../tools/oracle/cases_math.json");
fn load_route(route: &str) -> (Value, Vec<Value>) {
    let path = format!(
        "{}/tests/fixtures/math_{route}.jsonl",
        env!("CARGO_MANIFEST_DIR")
    );
    let contents = std::fs::read_to_string(path).expect("committed oracle fixture");
    let mut lines = contents.lines();
    let header: Value = serde_json::from_str(lines.next().expect("fixture header")).unwrap();
    let rows = lines
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    (header, rows)
}

#[cfg(feature = "alloc")]
mod replay {
    use super::*;
    use ricemath_uncertain::{Uncertain, correlated_values};

    fn evaluate(node: &Value, inputs: &[Uncertain]) -> Uncertain {
        if let Some(index) = node["input"].as_u64() {
            return inputs[usize::try_from(index).unwrap()].clone();
        }
        if let Some(constant) = node["constant"].as_f64() {
            return Uncertain::exact(constant);
        }
        let args = node["args"].as_array().unwrap();
        let left = evaluate(&args[0], inputs);
        if node["op"] == "neg" {
            return -left;
        }
        let op = node["op"].as_str().unwrap();
        match op {
            "exp" => return left.exp(),
            "exp2" => return left.exp2(),
            "exp_m1" => return left.exp_m1(),
            "ln" => return left.ln(),
            "ln_1p" => return left.ln_1p(),
            "log10" => return left.log10(),
            "log2" => return left.log2(),
            "sqrt" => return left.sqrt(),
            "cbrt" => return left.cbrt(),
            "sin" => return left.sin(),
            "cos" => return left.cos(),
            "tan" => return left.tan(),
            "asin" => return left.asin(),
            "acos" => return left.acos(),
            "atan" => return left.atan(),
            "sinh" => return left.sinh(),
            "cosh" => return left.cosh(),
            "tanh" => return left.tanh(),
            "asinh" => return left.asinh(),
            "acosh" => return left.acosh(),
            "atanh" => return left.atanh(),
            "abs" => return left.abs(),
            "erf" => return ricemath_uncertain::erf(&left),
            "erfc" => return ricemath_uncertain::erfc(&left),
            "gamma" => return ricemath_uncertain::gamma(&left),
            _ => {}
        }
        let right = evaluate(&args[1], inputs);
        match op {
            "add" => left + right,
            "sub" => left - right,
            "mul" => left * right,
            "div" => left / right,
            "log" => left.log(right.nominal()),
            "powi" => left.powi(args[1]["constant"].as_i64().unwrap().try_into().unwrap()),
            "powf" => left.powf(right.nominal()),
            "pow" => left.pow(&right),
            "atan2" => left.atan2(&right),
            "hypot" => left.hypot(&right),
            op => panic!("unknown operation {op}"),
        }
    }

    fn check(actual: f64, expected: &Value, tolerance: f64, context: &str, maximum: &mut f64) {
        let expected: f64 = expected.as_str().unwrap().parse().unwrap();
        if !expected.is_finite() {
            assert!(
                if expected.is_nan() {
                    actual.is_nan()
                } else {
                    actual.partial_cmp(&expected) == Some(core::cmp::Ordering::Equal)
                },
                "{context}: {actual} != {expected}"
            );
            return;
        }
        let scale = if expected == 0.0 { 1.0 } else { expected.abs() };
        let error = (actual - expected).abs() / scale;
        assert!(
            actual.is_finite() && error <= tolerance,
            "{context}: {actual} != {expected}, error {error:e}"
        );
        *maximum = maximum.max(error);
    }

    fn check_derivatives(
        case: &Value, row: &Value, nominals: &[f64],
        skips: Option<&serde_json::Map<String, Value>>, tolerance: f64,
        context: &str, stats: (&mut [f64; 4], &mut [usize; 4]),
    ) {
        let (maxima, skipped_components) = stats;
        let independent: Vec<_> = nominals
            .iter()
            .map(|&v| Uncertain::new(v, 1.0).unwrap())
            .collect();
        let partials = evaluate(&case["expression"], &independent);
        let derivatives: Vec<_> = partials.derivatives().collect();
        for (index, (input, expected)) in independent
            .iter()
            .zip(row["derivatives"].as_array().unwrap())
            .enumerate()
        {
            if skips.is_some_and(|skips| skips.contains_key(&format!("d{index}"))) {
                skipped_components[2 + index] += 1;
                continue;
            }
            let id = input.derivatives().next().unwrap().0;
            let actual = derivatives
                .iter()
                .find(|(key, _)| *key == id)
                .map_or(0.0, |(_, derivative)| *derivative);
            check(
                actual,
                expected,
                tolerance,
                context,
                &mut maxima[2 + index],
            );
        }
    }

    fn case_covariance(case: &Value) -> Vec<Vec<f64>> {
        let covariance = case["covariance"]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| {
                    row.as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_f64().unwrap())
                        .collect()
                })
                .collect();
        covariance
    }

    fn replay(route: &str) {
        let source: Value = serde_json::from_str(CASES).unwrap();
        let cases = source["cases"].as_array().unwrap();
        let (header, rows) = load_route(route);

        assert_eq!(cases.len(), rows.len());

        let mut maxima = [0.0_f64; 4];
        let mut endpoints = 0;
        let mut skipped_components = [0_usize; 4];
        for (case, row) in cases.iter().zip(rows) {
            assert_eq!(case["id"], row["id"]);
            let tolerance = header["tolerance_rel_by_function"][case["function"].as_str().unwrap()]
                .as_f64()
                .unwrap_or_else(|| header["tolerance_rel"].as_f64().unwrap());
            let context = format!("route {route} case {}", case["id"]);
            let nominals: Vec<_> = case["nominals"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap())
                .collect();
            let covariance = case_covariance(case);
            let inputs = correlated_values(&nominals, &covariance).unwrap();
            let value = evaluate(&case["expression"], &inputs);
            if case["undefined_derivative"] == true {
                endpoints += 1;
                // U4 intentionally differs from raw X exceptions and abs(0)'s slope.
                assert!(value.std_dev().is_nan(), "{context}: U4 deviation");
                if route == "o" {
                    check(
                        value.nominal(),
                        &row["nominal"],
                        tolerance,
                        &context,
                        &mut maxima[0],
                    );
                }
                continue;
            }
            check(
                value.nominal(),
                &row["nominal"],
                tolerance,
                &context,
                &mut maxima[0],
            );
            // Only explicit per-component annotations may exclude route X values.
            let skips = if route == "x" {
                let skips = row["x_skip"].as_object().expect("route X skip object");
                assert!(
                    skips
                        .keys()
                        .all(|key| matches!(key.as_str(), "std_dev" | "d0" | "d1"))
                );
                Some(skips)
            } else {
                None
            };
            if skips.is_some_and(|skips| skips.contains_key("std_dev")) {
                skipped_components[1] += 1;
            } else {
                check(
                    value.std_dev(),
                    &row["std_dev"],
                    tolerance,
                    &context,
                    &mut maxima[1],
                );
            }
            check_derivatives(case, &row, &nominals, skips, tolerance, &context,
                (&mut maxima, &mut skipped_components));
        }
        println!(
            "route {route}: {} cases, max errors [nominal, std_dev, d0, d1] {maxima:?}, U4 endpoints {endpoints}, explicitly skipped [nominal, std_dev, d0, d1] {skipped_components:?}",
            cases.len()
        );
    }

    #[test]
    fn route_x() {
        replay("x");
    }
    #[test]
    fn route_o() {
        replay("o");
    }
}
