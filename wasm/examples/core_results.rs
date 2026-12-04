//! Print host core results as hexadecimal bits for the Node WebAssembly replay.
#![expect(
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::print_stdout,
    clippy::too_many_lines,
    clippy::unwrap_used,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use ricemath_uncertain::{
    Uncertain, UncertainError, correlated_values, correlation, covariance, covariance_matrix,
    monte_carlo,
};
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

fn raw(value: f64) -> String {
    format!("{:016x}", value.to_bits())
}

fn join(values: &[f64]) -> String {
    values.iter().map(|v| raw(*v)).collect::<Vec<_>>().join(";")
}

fn pair(value: &Uncertain) -> String {
    format!("{}/{}", bits(value.nominal()), bits(value.std_dev()))
}

/// Status code of the C interface for each error kind.
fn status_of(error: UncertainError) -> u8 {
    match error {
        UncertainError::InvalidStdDev => 1,
        UncertainError::DimensionMismatch => 2,
        UncertainError::NonFiniteCovariance => 3,
        UncertainError::NotSymmetric => 4,
        UncertainError::NotPositiveSemidefinite => 8,
        _ => 9,
    }
}

type Case = (Vec<f64>, Vec<f64>, Vec<String>);

/// Flat cases only: every argument is an input or a constant, on a diagonal covariance.
fn flat_case(case: &Value) -> Option<Case> {
    let nominals: Vec<f64> = serde_json::from_value(case["nominals"].clone()).ok()?;
    let covariance: Vec<Vec<f64>> = serde_json::from_value(case["covariance"].clone()).ok()?;
    let diagonal = covariance
        .iter()
        .enumerate()
        .all(|(i, row)| row.iter().enumerate().all(|(j, v)| i == j || *v == 0.0));
    let args = case["expression"]["args"].as_array()?;
    let mut spec = Vec::new();
    for arg in args {
        if let Some(i) = arg["input"].as_u64() {
            spec.push(format!("i{i}"));
        } else {
            spec.push(format!("c{}", raw(arg["constant"].as_f64()?)));
        }
    }
    let stds = covariance
        .iter()
        .enumerate()
        .map(|(i, row)| row[i].sqrt())
        .collect();
    diagonal.then_some((nominals, stds, spec))
}

/// Opt-in line format: `R`, function, nominals, deviations, arguments, status, result, detail.
/// A `-` field is none. `END` closes the list with the line count.
fn records() {
    let mut count = 0_usize;
    let mut per_op = std::collections::BTreeMap::<String, usize>::new();
    let mut accessors = 0;
    let mut emit = |line: String| {
        println!("{line}");
        count += 1;
    };
    for source in [
        include_str!("../../tools/oracle/cases_arith.json"),
        include_str!("../../tools/oracle/cases_math.json"),
    ] {
        let data: Value = serde_json::from_str(source).unwrap();
        for case in data["cases"].as_array().unwrap() {
            let op = case["expression"]["op"].as_str().unwrap_or("").to_string();
            let Some((nominals, stds, spec)) = flat_case(case) else {
                continue;
            };
            let taken = per_op.entry(op.clone()).or_insert(0);
            if op.is_empty() || *taken >= 3 {
                continue;
            }
            let inputs: Option<Vec<_>> = nominals
                .iter()
                .zip(&stds)
                .map(|(n, s)| Uncertain::new(*n, *s).ok())
                .collect();
            let Some(inputs) = inputs else { continue };
            *taken += 1;
            let result = evaluate_core(&case["expression"], &inputs);
            let head = format!(
                "R\t{op}\t{}\t{}\t{}",
                join(&nominals),
                join(&stds),
                spec.join(",")
            );
            emit(format!("{head}\t0\t{}\t-", pair(&result)));
            if inputs.len() >= 2 && accessors < 2 {
                accessors += 1;
                let head =
                    |f: &str, a: &str| format!("R\t{f}\t{}\t{}\t{a}", join(&nominals), join(&stds));
                let (x, y) = (&inputs[0], &inputs[1]);
                emit(format!(
                    "{}\t0\t{}\t-",
                    head("nominal", "i0"),
                    bits(x.nominal())
                ));
                emit(format!(
                    "{}\t0\t{}\t-",
                    head("std_dev", "i0"),
                    bits(x.std_dev())
                ));
                emit(format!(
                    "{}\t0\t{}\t-",
                    head("variance", "i0"),
                    bits(x.variance())
                ));
                emit(format!(
                    "{}\t0\t{}\t-",
                    head("covariance", "i0,i1"),
                    bits(covariance(x, y))
                ));
                emit(format!(
                    "{}\t0\t{}\t-",
                    head("correlation", "i0,i1"),
                    bits(correlation(x, y))
                ));
                emit(format!(
                    "{}\t0\t{}\t-",
                    head("clone", "i0"),
                    pair(&x.clone())
                ));
                emit(format!(
                    "{}\t0\t{}\t-",
                    head("exact", "i0"),
                    pair(&Uncertain::exact(x.nominal()))
                ));
            }
        }
    }
    let data: Value =
        serde_json::from_str(include_str!("../../tools/oracle/cases_arith.json")).unwrap();
    let two = data["cases"].as_array().unwrap().iter().find_map(|case| {
        let (n, s, _) = flat_case(case)?;
        (n.len() == 2).then_some((n, s))
    });
    if let Some((n, s)) = two {
        let (p, q) = (s[0] * s[0], s[1] * s[1]);
        let off = p + q + 1.0;
        let negative = -s[0];
        let new_error = Uncertain::new(n[0], negative).err().map(status_of);
        if let Some(status) = new_error {
            emit(format!(
                "R\tnew\t{}\t{}\t-\t{status}\t-\t-",
                join(&n[..1]),
                join(&[negative])
            ));
        }
        for (cov, flat) in [
            (vec![vec![p]], vec![p]),
            (
                vec![vec![f64::INFINITY, 0.0], vec![0.0, q]],
                vec![f64::INFINITY, 0.0, 0.0, q],
            ),
            (vec![vec![p, off], vec![-off, q]], vec![p, off, -off, q]),
            (vec![vec![p, off], vec![off, q]], vec![p, off, off, q]),
        ] {
            if let Err(error) = correlated_values(&n, &cov) {
                emit(format!(
                    "R\tcorrelated_values\t{}\t{}\t-\t{}\t-\t-",
                    join(&n),
                    join(&flat),
                    status_of(error)
                ));
            }
        }
    }
    println!("END\t{count}");
}

fn main() {
    if std::env::args().any(|arg| arg == "--records") {
        records();
        return;
    }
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
