//! Print host core results as hexadecimal bits for the Node WebAssembly replay.
use ricemath_uncertain::{Uncertain, correlated_values, covariance_matrix};
use serde_json::{Value, json};

fn evaluate_core(node: &Value, inputs: &[Uncertain]) -> Uncertain {
    if let Some(i) = node["input"].as_u64() {
        return inputs[i as usize].clone();
    }
    if let Some(value) = node["constant"].as_f64() {
        return Uncertain::exact(value);
    }
    let args = node["args"].as_array().unwrap();
    let left = evaluate_core(&args[0], inputs);
    let op = node["op"].as_str().unwrap();
    match op {
        "neg" => return -left,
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
    let right = evaluate_core(&args[1], inputs);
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
        _ => panic!("unknown operation {op}"),
    }
}

fn bits(value: f64) -> String {
    if value.is_nan() {
        "nan".into()
    } else {
        format!("{:016x}", value.to_bits())
    }
}

fn main() {
    for (file, source) in [
        (
            "cases_arith.json",
            include_str!("../../tools/oracle/cases_arith.json"),
        ),
        (
            "cases_math.json",
            include_str!("../../tools/oracle/cases_math.json"),
        ),
    ] {
        let data: Value = serde_json::from_str(source).unwrap();
        for case in data["cases"].as_array().unwrap() {
            let nominals: Vec<f64> = serde_json::from_value(case["nominals"].clone()).unwrap();
            let covariance: Vec<Vec<f64>> =
                serde_json::from_value(case["covariance"].clone()).unwrap();
            let inputs = correlated_values(&nominals, &covariance).unwrap();
            let result = evaluate_core(&case["expression"], &inputs);
            let values: Vec<_> = std::iter::once(result.clone()).chain(inputs).collect();
            let matrix: Vec<_> = covariance_matrix(&values)
                .into_iter()
                .flatten()
                .map(bits)
                .collect();
            println!(
                "{}",
                json!({
                    "file": file, "id": case["id"], "nominal": bits(result.nominal()),
                    "std_dev": bits(result.std_dev()), "matrix": matrix,
                })
            );
        }
    }
}
