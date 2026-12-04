//! Print host core results as hexadecimal bits for the Node WebAssembly replay.
#![expect(
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::print_stdout,
    clippy::unwrap_used,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use ricemath_uncertain::{Uncertain, correlated_values, covariance_matrix, monte_carlo};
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

// R name status, followed by three arrays (rows columns binary64 cells).
// An absent array is `0 0 -`; END carries the total record count.
fn record(name: &str, a: &[Vec<f64>], b: &[Vec<f64>], result: &[Vec<f64>]) {
    print!("R {name} 0");
    for array in [a, b, result] {
        print!(" {} {}", array.len(), array.first().map_or(0, Vec::len));
        if array.is_empty() {
            print!(" -");
        }
        for value in array.iter().flatten() {
            print!(" {:016x}", value.to_bits());
        }
    }
    println!();
}

fn affine(values: &[Uncertain], bases: &[Uncertain]) -> Vec<Vec<f64>> {
    let ids: Vec<_> = bases
        .iter()
        .flat_map(Uncertain::derivatives)
        .map(|(id, _)| id)
        .fold(Vec::new(), |mut ids, id| {
            if !ids.contains(&id) {
                ids.push(id);
            }
            ids
        });
    values
        .iter()
        .map(|value| {
            let mut row = vec![value.nominal(), 0.0];
            for (index, id) in ids.iter().enumerate() {
                row.push(f64::from(u32::try_from(index + 1).unwrap()));
                row.push(
                    value
                        .derivatives()
                        .find(|(key, _)| key == id)
                        .map_or(0.0, |(_, d)| d),
                );
            }
            row
        })
        .collect()
}

fn case_records(
    case: &Value,
    nominals: &[f64],
    covariance: &[Vec<f64>],
    inputs: &[Uncertain],
    result: &Uncertain,
    identity: &mut u64,
) {
    let expression = &case["expression"];
    let op = expression["op"].as_str().unwrap();
    let argument = evaluate_core(&expression["args"][0], inputs);
    if ["erf", "erfc", "gamma"].contains(&op) {
        record(
            op,
            &affine(core::slice::from_ref(&argument), inputs),
            &[],
            &affine(core::slice::from_ref(result), inputs),
        );
    } else {
        record(op, &[], &[], &[]);
    }
    let mut constructed = affine(inputs, inputs);
    for row in &mut constructed {
        for column in (2..row.len()).step_by(2) {
            row[column] += f64::from(u32::try_from(*identity - 4_503_599_627_370_496).unwrap())
                + 4_503_599_627_370_495.0;
        }
    }
    *identity += u64::try_from(inputs.len()).unwrap();
    record(
        "correlated_values",
        &[nominals.to_vec()],
        covariance,
        &constructed,
    );
    let values: Vec<_> = core::iter::once(result.clone())
        .chain(inputs.iter().cloned())
        .collect();
    record(
        "covariance_matrix",
        &affine(&values, inputs),
        &[],
        &covariance_matrix(&values),
    );
    for name in ["covariance", "correlation"] {
        let number = if name == "covariance" {
            ricemath_uncertain::covariance(result, &inputs[0])
        } else {
            ricemath_uncertain::correlation(result, &inputs[0])
        };
        record(
            name,
            &affine(core::slice::from_ref(result), inputs),
            &affine(&[inputs[0].clone()], inputs),
            &[vec![number]],
        );
    }
}

fn main() {
    let records = std::env::args().any(|arg| arg == "--xll-records");
    let mut count = 0;
    let mut identity = 4_503_599_627_370_496;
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
            if records {
                case_records(
                    case,
                    &nominals,
                    &covariance,
                    &inputs,
                    &result,
                    &mut identity,
                );
                count += 5;
                continue;
            }
            let values: Vec<_> = core::iter::once(result.clone()).chain(inputs).collect();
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
    if records {
        println!("END {count}");
        return;
    }
    let mut linear = vec![Uncertain::new(2.0, 0.3).unwrap()];
    linear
        .extend(correlated_values(&[1.0, -0.5], &[vec![0.04, 0.012], vec![0.012, 0.09]]).unwrap());
    let linear_fn = |v: &[f64]| 3.0 * v[0] - 2.0 * v[1] + 0.5 * v[2] + 1.0;
    let exp = [Uncertain::new(1.0, 0.5).unwrap()];
    let sin_times = [
        Uncertain::new(1.0, 0.2).unwrap(),
        Uncertain::new(-3.0, 1.5).unwrap(),
    ];
    let seed = 20_261_129;
    for (name, result) in [
        ("linear", monte_carlo(&linear, linear_fn, 20_000, seed)),
        ("exp", monte_carlo(&exp, |v| libm::exp(v[0]), 20_000, seed)),
        (
            "sin_times",
            monte_carlo(&sin_times, |v| libm::sin(v[0]) * v[1], 20_000, seed),
        ),
        ("no_samples", monte_carlo(&linear, linear_fn, 0, seed)),
    ] {
        println!(
            "{}",
            json!({
                "mc": name, "samples": result.samples, "seed": seed.to_string(),
                "mean": bits(result.mean), "std_dev": bits(result.std_dev),
                "low": bits(result.low), "high": bits(result.high),
            })
        );
    }
}
