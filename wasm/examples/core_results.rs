//! Print host core results as hexadecimal bits for the Node WebAssembly replay.
#![expect(
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::print_stdout,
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

<<<<<<< HEAD
// R name status, three arrays (rows columns binary64 cells; absent: `0 0 -`), END count.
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
=======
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

type Inputs = (Vec<f64>, Vec<f64>);

fn head(function: &str, (nominals, stds): &Inputs, args: &str) -> String {
    format!("R\t{function}\t{}\t{}\t{args}", join(nominals), join(stds))
}

fn accessor_records(given: &Inputs, inputs: &[Uncertain], out: &mut Vec<String>) {
    let (x, y) = (&inputs[0], &inputs[1]);
    let rows = [
        ("nominal", "i0", bits(x.nominal())),
        ("std_dev", "i0", bits(x.std_dev())),
        ("variance", "i0", bits(x.variance())),
        ("covariance", "i0,i1", bits(covariance(x, y))),
        ("correlation", "i0,i1", bits(correlation(x, y))),
        ("clone", "i0", pair(&x.clone())),
        ("exact", "i0", pair(&Uncertain::exact(x.nominal()))),
    ];
    for (function, args, result) in rows {
        out.push(format!("{}\t0\t{result}\t-", head(function, given, args)));
    }
}

fn op_records(out: &mut Vec<String>) {
    let mut per_op = std::collections::BTreeMap::<String, usize>::new();
    let mut accessors = 0;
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
            let inputs: Option<Vec<_>> = nominals
                .iter()
                .zip(&stds)
                .map(|(n, s)| Uncertain::new(*n, *s).ok())
                .collect();
            let Some(inputs) = inputs.filter(|_| !op.is_empty() && *taken < 3) else {
                continue;
            };
            *taken += 1;
            let result = evaluate_core(&case["expression"], &inputs);
            let given = (nominals, stds);
            out.push(format!(
                "{}\t0\t{}\t-",
                head(&op, &given, &spec.join(",")),
                pair(&result)
            ));
            if inputs.len() >= 2 && accessors < 2 {
                accessors += 1;
                accessor_records(&given, &inputs, out);
            }
        }
    }
}

fn error_records(out: &mut Vec<String>) {
    let data: Value =
        serde_json::from_str(include_str!("../../tools/oracle/cases_arith.json")).unwrap();
    let two = data["cases"].as_array().unwrap().iter().find_map(|case| {
        let (n, s, _) = flat_case(case)?;
        (n.len() == 2).then_some((n, s))
    });
    let Some((n, s)) = two else { return };
    let (p, q) = (s[0] * s[0], s[1] * s[1]);
    let off = p + q + 1.0;
    if let Err(error) = Uncertain::new(n[0], -s[0]) {
        let given = (n[..1].to_vec(), vec![-s[0]]);
        out.push(format!(
            "{}\t{}\t-\t-",
            head("new", &given, "-"),
            status_of(error)
        ));
    }
    for flat in [
        vec![p],
        vec![f64::INFINITY, 0.0, 0.0, q],
        vec![p, off, -off, q],
        vec![p, off, off, q],
    ] {
        let rows: Vec<Vec<f64>> = flat.chunks(2).map(<[f64]>::to_vec).collect();
        let rows = if flat.len() == 1 {
            vec![flat.clone()]
        } else {
            rows
        };
        if let Err(error) = correlated_values(&n, &rows) {
            let given = (n.clone(), flat);
            out.push(format!(
                "{}\t{}\t-\t-",
                head("correlated_values", &given, "-"),
                status_of(error)
            ));
        }
    }
}

/// Opt-in line format: `R`, function, nominals, deviations, arguments, status, result, detail.
/// A `-` field is none. `END` closes the list with the line count.
fn records() {
    let mut out = Vec::new();
    op_records(&mut out);
    error_records(&mut out);
    for line in &out {
        println!("{line}");
    }
    println!("END\t{}", out.len());
}

fn main() {
    if std::env::args().any(|arg| arg == "--records") {
        records();
        return;
    }
>>>>>>> 762e8fd0cba87b912ea7afb465f9d5678f05c252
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
