//! Validate oracle data only, without calling the library or requiring Python.
#![expect(
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use serde_json::Value;
use std::collections::BTreeMap;

const FUNCTIONS: [&str; 31] = [
    "exp", "exp2", "exp_m1", "ln", "ln_1p", "log10", "log2", "log", "sqrt", "cbrt", "powi", "powf",
    "pow", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "asinh",
    "acosh", "atanh", "hypot", "abs", "erf", "erfc", "gamma",
];

fn number(value: &Value) -> f64 {
    let text = value.as_str().expect("numbers are strings");
    let parsed: f64 = text.parse().expect("binary64-compatible number");
    if !parsed.is_finite() {
        assert!(["NaN", "inf", "-inf"].contains(&text));
    }
    parsed
}

fn tolerance(value: &Value) {
    let value = value.as_f64().expect("numeric tolerance");
    assert!(value.is_finite() && value > 0.0);
}

#[test]
fn math_fixture_headers_and_counts() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let source: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("tools/oracle/cases_math.json")).unwrap(),
    )
    .unwrap();
    let cases = source["cases"].as_array().unwrap();
    let mut counts = BTreeMap::new();
    let mut compositions = BTreeMap::new();
    for (id, case) in cases.iter().enumerate() {
        assert_eq!(case["id"], id);
        let function = case["function"].as_str().unwrap();
        assert!(FUNCTIONS.contains(&function));
        *counts.entry(function).or_insert(0) += 1;
        if case["composed"] == true {
            *compositions.entry(function).or_insert(0) += 1;
            assert!(
                ["add", "sub", "mul", "div"].contains(&case["expression"]["op"].as_str().unwrap())
            );
        }
    }
    assert_eq!(counts.len(), FUNCTIONS.len());
    for function in FUNCTIONS {
        assert!(counts[function] >= 60, "{function}");
        assert!(compositions[function] >= 10, "{function}");
    }
    // Revision 2 preserves raw oracle behavior; U4 belongs to later crate tests.
    for (function, points) in [
        ("sqrt", vec![0.0]),
        ("abs", vec![0.0]),
        ("asin", vec![-1.0, 1.0]),
        ("acos", vec![-1.0, 1.0]),
        ("ln", vec![0.0]),
        ("ln_1p", vec![-1.0]),
        ("acosh", vec![1.0]),
        ("atanh", vec![-1.0, 1.0]),
        ("cbrt", vec![0.0]),
        ("hypot", vec![0.0]),
        ("atan2", vec![0.0]),
    ] {
        for point in points {
            assert!(cases.iter().any(|case| case["function"] == function
                && case["nominals"][0].as_f64() == Some(point)
                && case["undefined_derivative"] == true));
        }
    }
    for route in ["x", "o"] {
        let bytes = std::fs::read(root.join(format!("tests/fixtures/math_{route}.jsonl"))).unwrap();
        assert!(bytes.len() < 4 * 1024 * 1024);
        let text = String::from_utf8(bytes).unwrap();
        let mut lines = text.lines();
        let header: Value = serde_json::from_str(lines.next().unwrap()).unwrap();
        assert_eq!(header["generator"], format!("gen_route_{route}_math.py"));
        assert_eq!(header["version"], "3");
        let (backend, precision) = if route == "x" {
            ("uncertainties 3.2.4", "binary64")
        } else {
            ("mpmath 1.3.0", "50 decimal digits")
        };
        assert_eq!(header["backend"], backend);
        assert_eq!(header["precision"], precision);
        let date = header["date"].as_str().unwrap();
        let date: Vec<_> = date.split('-').map(|x| x.parse::<u32>().unwrap()).collect();
        assert_eq!(date.len(), 3);
        assert!(date[0] > 0 && (1..=12).contains(&date[1]) && (1..=31).contains(&date[2]));
        tolerance(&header["tolerance_rel"]);
        for (function, value) in header["tolerance_rel_by_function"].as_object().unwrap() {
            assert!(FUNCTIONS.contains(&function.as_str()));
            tolerance(value);
            if route == "x" {
                assert!(value.as_f64().unwrap() <= 1e-9);
            }
            assert!(value.as_f64().unwrap() > header["tolerance_rel"].as_f64().unwrap());
        }
        if route == "x" {
            assert_eq!(
                header["comparison"],
                "abs(O - X) / abs(X) when X != 0; abs(O - X) when X == 0"
            );
        }
        let mut regular = BTreeMap::new();
        let mut limited = BTreeMap::new();
        let rows: Vec<Value> = lines
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(rows.len(), cases.len());
        for (case, row) in cases.iter().zip(rows) {
            assert_eq!(row["id"], case["id"]);
            assert_eq!(row["function"], case["function"]);
            if route == "x" {
                let skips = row["x_skip"].as_object().expect("component skip map");
                for (component, reason) in skips {
                    assert!(["std_dev", "d0", "d1"].contains(&component.as_str()));
                    assert!(
                        [
                            "tiny_value",
                            "saturated_zero",
                            "overflow_inf",
                            "numerical_derivative_near_pole",
                            "numerical_derivative",
                            "derivative_cancellation"
                        ]
                        .contains(&reason.as_str().unwrap())
                    );
                }
                if case["undefined_derivative"] == true {
                    assert!(skips.is_empty());
                } else {
                    let function = case["function"].as_str().unwrap();
                    *regular.entry(function).or_insert(0) += 1;
                    if skips.values().any(|reason| {
                        [
                            "tiny_value",
                            "saturated_zero",
                            "overflow_inf",
                            "numerical_derivative_near_pole",
                        ]
                        .contains(&reason.as_str().unwrap())
                    }) {
                        *limited.entry(function).or_insert(0) += 1;
                    }
                }
            }
            let outcome = row[format!("{route}_outcome")].as_str().unwrap();
            match outcome {
                "values" => {
                    number(&row["nominal"]);
                    let std_dev = number(&row["std_dev"]);
                    assert!(std_dev.is_nan() || std_dev >= 0.0);
                    let derivatives = row["derivatives"].as_array().unwrap();
                    assert_eq!(
                        derivatives.len(),
                        case["nominals"].as_array().unwrap().len()
                    );
                    for derivative in derivatives {
                        number(derivative);
                    }
                }
                "raises" => {
                    assert!(
                        ["ValueError", "ZeroDivisionError", "OverflowError"]
                            .contains(&row["exception"].as_str().unwrap())
                    );
                }
                "undefined_derivative" | "nonfinite_nominal" => {
                    assert_eq!(route, "o");
                    assert_eq!(case["undefined_derivative"], true);
                    let nominal = number(&row["nominal"]);
                    assert_eq!(nominal.is_finite(), outcome == "undefined_derivative");
                }
                _ => panic!("unexpected outcome {outcome}"),
            }
        }
        for (function, count) in limited {
            assert!(count * 10 <= regular[function], "{function}");
        }
    }
}

#[test]
fn route_o_exp_m1_extreme_derivative_is_nonzero() {
    let load = |route| -> (Value, Vec<Value>) {
        let path = format!(
            "{}/tests/fixtures/math_{route}.jsonl",
            env!("CARGO_MANIFEST_DIR")
        );
        let contents = std::fs::read_to_string(path).unwrap();
        let mut lines = contents.lines();
        let header = serde_json::from_str(lines.next().unwrap()).unwrap();
        (
            header,
            lines
                .map(|line| serde_json::from_str(line).unwrap())
                .collect(),
        )
    };
    let (header, xs) = load("x");
    let (_, os) = load("o");
    assert_eq!(os[160]["id"], 160);
    assert_eq!(os[160]["function"], "exp_m1");
    let actual = number(&os[160]["derivatives"][0]);
    let expected = number(&xs[160]["derivatives"][0]);
    assert_ne!(actual, 0.0);
    assert!((actual / expected - 1.0).abs() <= header["tolerance_rel"].as_f64().unwrap());
}
