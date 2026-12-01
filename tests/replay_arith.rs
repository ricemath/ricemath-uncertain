//! Replays independently generated arithmetic answers; metadata checks need no alloc feature.
#![cfg_attr(
    feature = "alloc",
    expect(
        clippy::cast_possible_truncation,
        reason = "lint standard v1 baseline: refactory clears it"
    )
)]
use serde_json::Value;

const CASES: &str = include_str!("../tools/oracle/cases_arith.json");

fn load_route(route: &str) -> (Value, Vec<Value>) {
    let path = format!(
        "{}/tests/fixtures/arith_{route}.jsonl",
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

fn validate_header(header: &Value, route: &str) {
    assert_eq!(header["generator"], format!("gen_route_{route}.py"));
    assert_eq!(header["version"], "1");
    let (precision, backend) = match route {
        "x" => ("binary64", "uncertainties 3.2.4"),
        "o" => ("50 decimal digits", "mpmath 1.3.0"),
        _ => panic!("unknown route"),
    };
    assert_eq!(header["precision"], precision);
    assert_eq!(header["backend"], backend);
    let date = header["date"].as_str().unwrap();
    assert_eq!(date.len(), 10);
    assert_eq!(&date[4..5], "-");
    assert_eq!(&date[7..8], "-");
    let year: u32 = date[..4].parse().unwrap();
    let month: u32 = date[5..7].parse().unwrap();
    let day: u32 = date[8..].parse().unwrap();
    assert!(year > 0 && (1..=12).contains(&month));
    let days = match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    assert!((1..=days).contains(&day));
    let tolerance = header["tolerance_rel"].as_f64().unwrap();
    assert!(tolerance.is_finite() && tolerance > 0.0 && tolerance < 1.0);
}

#[test]
fn fixture_headers_and_counts() {
    let source: Value = serde_json::from_str(CASES).unwrap();
    let cases = source["cases"].as_array().unwrap();
    assert!(cases.len() >= 2000);
    for route in ["x", "o"] {
        let (header, rows) = load_route(route);
        validate_header(&header, route);
        assert_eq!(rows.len(), cases.len());
        for (index, (case, row)) in cases.iter().zip(&rows).enumerate() {
            assert_eq!(case["id"].as_u64().unwrap(), index as u64);
            assert_eq!(row["id"], case["id"]);
            assert_eq!(
                row["derivatives"].as_array().unwrap().len(),
                case["nominals"].as_array().unwrap().len()
            );
            for number in core::iter::once(&row["nominal"])
                .chain(core::iter::once(&row["std_dev"]))
                .chain(row["derivatives"].as_array().unwrap())
            {
                assert!(number.as_str().unwrap().parse::<f64>().unwrap().is_finite());
            }
            assert!(row["std_dev"].as_str().unwrap().parse::<f64>().unwrap() >= 0.0);
        }
    }
}

#[cfg(feature = "alloc")]
mod replay {
    use super::*;
    use ricemath_uncertain::{Uncertain, correlated_values};

    fn evaluate(node: &Value, inputs: &[Uncertain]) -> Uncertain {
        if let Some(index) = node["input"].as_u64() {
            return inputs[index as usize].clone();
        }
        if let Some(constant) = node["constant"].as_f64() {
            return Uncertain::exact(constant);
        }
        let args = node["args"].as_array().unwrap();
        let left = evaluate(&args[0], inputs);
        if node["op"] == "neg" {
            return -left;
        }
        let right = evaluate(&args[1], inputs);
        match node["op"].as_str().unwrap() {
            "add" => left + right,
            "sub" => left - right,
            "mul" => left * right,
            "div" => left / right,
            op => panic!("unknown operation {op}"),
        }
    }

    fn check(actual: f64, expected: &Value, tolerance: f64, context: &str, maximum: &mut f64) {
        let expected: f64 = expected.as_str().unwrap().parse().unwrap();
        let scale = if expected == 0.0 { 1.0 } else { expected.abs() };
        let error = (actual - expected).abs() / scale;
        assert!(
            actual.is_finite() && error <= tolerance,
            "{context}: {actual} != {expected}, error {error:e}"
        );
        *maximum = maximum.max(error);
    }

    fn replay(route: &str) {
        let source: Value = serde_json::from_str(CASES).unwrap();
        let cases = source["cases"].as_array().unwrap();
        let (header, rows) = load_route(route);
        validate_header(&header, route);
        assert_eq!(cases.len(), rows.len());
        let tolerance = header["tolerance_rel"].as_f64().unwrap();
        let mut maximum: f64 = 0.0;
        for (case, row) in cases.iter().zip(rows) {
            assert_eq!(case["id"], row["id"]);
            let context = format!("route {route} case {}", case["id"]);
            let nominals: Vec<_> = case["nominals"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap())
                .collect();
            let covariance: Vec<Vec<_>> = case["covariance"]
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
            let inputs = correlated_values(&nominals, &covariance).unwrap();
            let value = evaluate(&case["expression"], &inputs);
            check(
                value.nominal(),
                &row["nominal"],
                tolerance,
                &context,
                &mut maximum,
            );
            check(
                value.std_dev(),
                &row["std_dev"],
                tolerance,
                &context,
                &mut maximum,
            );
            let independent: Vec<_> = nominals
                .iter()
                .map(|&v| Uncertain::new(v, 1.0).unwrap())
                .collect();
            let partials = evaluate(&case["expression"], &independent);
            let derivatives: Vec<_> = partials.derivatives().collect();
            for (input, expected) in independent
                .iter()
                .zip(row["derivatives"].as_array().unwrap())
            {
                let id = input.derivatives().next().unwrap().0;
                let actual = derivatives
                    .iter()
                    .find(|(key, _)| *key == id)
                    .map_or(0.0, |(_, derivative)| *derivative);
                check(actual, expected, tolerance, &context, &mut maximum);
            }
        }
        println!(
            "route {route}: {} cases, maximum scaled relative error {maximum:e}",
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
