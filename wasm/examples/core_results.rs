//! Print host core results as hexadecimal bits for the Node WebAssembly replay.
use core::error::Error;
use ricemath_uncertain::{
    correlated_values, correlation, covariance, covariance_matrix, monte_carlo, Uncertain,
    UncertainError,
};
use serde_json::{json, Value};
use std::io::Write as _;

type Outcome<T> = Result<T, Box<dyn Error>>;

fn evaluate_core(node: &Value, inputs: &[Uncertain]) -> Outcome<Uncertain> {
    if let Some(i) = node["input"].as_u64() {
        let input = inputs.get(usize::try_from(i)?);
        return Ok(input.ok_or("input index")?.clone());
    }
    if let Some(value) = node["constant"].as_f64() {
        return Ok(Uncertain::exact(value));
    }
    let args = node["args"].as_array().ok_or("arguments")?;
    let left = evaluate_core(args.first().ok_or("first argument")?, inputs)?;
    let op = node["op"].as_str().ok_or("operation name")?;
    if let Some(value) = unary_core(op, &left) {
        return Ok(value);
    }
    let second = args.get(1).ok_or("second argument")?;
    let right = evaluate_core(second, inputs)?;
    Ok(match op {
        "add" => left + right,
        "sub" => left - right,
        "mul" => left * right,
        "div" => left / right,
        "log" => left.log(right.nominal()),
        "powi" => left.powi(
            second["constant"]
                .as_i64()
                .ok_or("integer exponent")?
                .try_into()?,
        ),
        "powf" => left.powf(right.nominal()),
        "pow" => left.pow(&right),
        "atan2" => left.atan2(&right),
        "hypot" => left.hypot(&right),
        _ => return Err(format!("unknown operation {op}").into()),
    })
}

fn unary_core(op: &str, left: &Uncertain) -> Option<Uncertain> {
    Some(match op {
        "neg" => -left.clone(),
        "exp" => left.exp(),
        "exp2" => left.exp2(),
        "exp_m1" => left.exp_m1(),
        "ln" => left.ln(),
        "ln_1p" => left.ln_1p(),
        "log10" => left.log10(),
        "log2" => left.log2(),
        "sqrt" => left.sqrt(),
        "cbrt" => left.cbrt(),
        "sin" => left.sin(),
        "cos" => left.cos(),
        "tan" => left.tan(),
        "asin" => left.asin(),
        "acos" => left.acos(),
        "atan" => left.atan(),
        "sinh" => left.sinh(),
        "cosh" => left.cosh(),
        "tanh" => left.tanh(),
        "asinh" => left.asinh(),
        "acosh" => left.acosh(),
        "atanh" => left.atanh(),
        "abs" => left.abs(),
        "erf" => ricemath_uncertain::erf(left),
        "erfc" => ricemath_uncertain::erfc(left),
        "gamma" => ricemath_uncertain::gamma(left),
        _ => return None,
    })
}

fn bits(value: f64) -> String {
    if value.is_nan() {
        "nan".into()
    } else {
        format!("{:016x}", value.to_bits())
    }
}

// R name status, three arrays (rows columns binary64 cells; absent: `0 0 -`), END count.
fn record(name: &str, a: &[Vec<f64>], b: &[Vec<f64>], result: &[Vec<f64>]) -> Outcome<()> {
    let mut out = std::io::stdout().lock();
    write!(out, "R {name} 0")?;
    for array in [a, b, result] {
        write!(
            out,
            " {} {}",
            array.len(),
            array.first().map_or(0, Vec::len)
        )?;
        if array.is_empty() {
            write!(out, " -")?;
        }
        for value in array.iter().flatten() {
            write!(out, " {:016x}", value.to_bits())?;
        }
    }
    writeln!(out)?;
    Ok(())
}

fn affine(values: &[Uncertain], bases: &[Uncertain]) -> Outcome<Vec<Vec<f64>>> {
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
                row.push(f64::from(u32::try_from(index + 1)?));
                row.push(
                    value
                        .derivatives()
                        .find(|(key, _)| key == id)
                        .map_or(0.0, |(_, d)| d),
                );
            }
            Ok(row)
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
) -> Outcome<()> {
    let expression = &case["expression"];
    let op = expression["op"].as_str().ok_or("operation name")?;
    let first = expression["args"].get(0).ok_or("first argument")?;
    let argument = evaluate_core(first, inputs)?;
    const UNARY: [&str; 26] = [
        "erf", "erfc", "gamma", "abs", "acos", "acosh", "asinh", "atan", "atanh", "cbrt", "cos",
        "cosh", "exp2", "exp_m1", "ln_1p", "log10", "log2", "neg", "sinh", "tan", "tanh", "asin",
        "exp", "ln", "sin", "sqrt",
    ];
    const BINARY: [&str; 7] = ["add", "atan2", "div", "hypot", "mul", "pow", "sub"];
    const SCALAR: [&str; 3] = ["log", "powf", "powi"];
    let second = expression["args"].get(1);
    let side = |index: usize| -> Outcome<Vec<Vec<f64>>> {
        let value = evaluate_core(&expression["args"][index], inputs)?;
        affine(core::slice::from_ref(&value), inputs)
    };
    if UNARY.contains(&op) {
        record(
            op,
            &affine(core::slice::from_ref(&argument), inputs)?,
            &[],
            &affine(core::slice::from_ref(result), inputs)?,
        )?;
    } else if BINARY.contains(&op) && second.is_some() {
        record(
            op,
            &side(0)?,
            &side(1)?,
            &affine(core::slice::from_ref(result), inputs)?,
        )?;
    } else if SCALAR.contains(&op) && second.is_some() {
        let constant = second
            .and_then(|arg| arg["constant"].as_f64())
            .ok_or("scalar argument")?;
        record(
            op,
            &affine(core::slice::from_ref(&argument), inputs)?,
            &[vec![constant]],
            &affine(core::slice::from_ref(result), inputs)?,
        )?;
    } else {
        record(op, &[], &[], &[])?;
    }
    let mut constructed = affine(inputs, inputs)?;
    for row in &mut constructed {
        for cell in row.iter_mut().skip(2).step_by(2) {
            *cell += f64::from(u32::try_from(*identity - 4_503_599_627_370_496)?)
                + 4_503_599_627_370_495.0;
        }
    }
    *identity += u64::try_from(inputs.len())?;
    record(
        "correlated_values",
        &[nominals.to_vec()],
        covariance,
        &constructed,
    )?;
    let values: Vec<_> = core::iter::once(result.clone())
        .chain(inputs.iter().cloned())
        .collect();
    record(
        "covariance_matrix",
        &affine(&values, inputs)?,
        &[],
        &covariance_matrix(&values),
    )?;
    let first = inputs.first().ok_or("first input")?;
    for name in ["covariance", "correlation"] {
        let number = if name == "covariance" {
            ricemath_uncertain::covariance(result, first)
        } else {
            correlation(result, first)
        };
        record(
            name,
            &affine(core::slice::from_ref(result), inputs)?,
            &affine(core::slice::from_ref(first), inputs)?,
            &[vec![number]],
        )?;
    }
    Ok(())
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
    let args = case.get("expression")?.get("args")?.as_array()?;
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
        .map(|(i, row)| row.get(i).map(|v| v.sqrt()))
        .collect::<Option<_>>()?;
    diagonal.then_some((nominals, stds, spec))
}

type Inputs = (Vec<f64>, Vec<f64>);

fn head(function: &str, (nominals, stds): &Inputs, args: &str) -> String {
    format!("R\t{function}\t{}\t{}\t{args}", join(nominals), join(stds))
}

fn accessor_records(given: &Inputs, inputs: &[Uncertain], out: &mut Vec<String>) {
    let [x, y, ..] = inputs else { return };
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

fn op_records(out: &mut Vec<String>) -> Outcome<()> {
    let mut per_op = std::collections::BTreeMap::<String, usize>::new();
    let mut accessors = 0;
    for source in [
        include_str!("../../tools/oracle/cases_arith.json"),
        include_str!("../../tools/oracle/cases_math.json"),
    ] {
        let data: Value = serde_json::from_str(source)?;
        for case in data.get("cases").and_then(Value::as_array).ok_or("cases")? {
            let op = case
                .get("expression")
                .and_then(|e| e.get("op")?.as_str())
                .unwrap_or("")
                .to_string();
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
            let result = evaluate_core(&case["expression"], &inputs)?;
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
    Ok(())
}

fn error_records(out: &mut Vec<String>) -> Outcome<()> {
    let data: Value = serde_json::from_str(include_str!("../../tools/oracle/cases_arith.json"))?;
    let two = data
        .get("cases")
        .and_then(Value::as_array)
        .ok_or("cases")?
        .iter()
        .find_map(|case| {
            let (n, s, _) = flat_case(case)?;
            (n.len() == 2).then_some((n, s))
        });
    let Some((n, s)) = two else { return Ok(()) };
    let (&[first_nominal, ..], &[s0, s1]) = (n.as_slice(), s.as_slice()) else {
        return Err("two inputs expected".into());
    };
    let (p, q) = (s0 * s0, s1 * s1);
    let off = p + q + 1.0;
    if let Err(error) = Uncertain::new(first_nominal, -s0) {
        let given = (vec![first_nominal], vec![-s0]);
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
    Ok(())
}

/// Opt-in line format: `R`, function, nominals, deviations, arguments, status, result, detail.
/// A `-` field is none. `END` closes the list with the line count.
fn records() -> Outcome<()> {
    let mut out = Vec::new();
    op_records(&mut out)?;
    error_records(&mut out)?;
    let mut stdout = std::io::stdout().lock();
    for line in &out {
        writeln!(stdout, "{line}")?;
    }
    writeln!(stdout, "END\t{}", out.len())?;
    Ok(())
}

fn main() -> Outcome<()> {
    if std::env::args().any(|arg| arg == "--records") {
        return records();
    }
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
        let data: Value = serde_json::from_str(source)?;
        for case in data.get("cases").and_then(Value::as_array).ok_or("cases")? {
            let nominals: Vec<f64> = serde_json::from_value(case["nominals"].clone())?;
            let covariance: Vec<Vec<f64>> = serde_json::from_value(case["covariance"].clone())?;
            let inputs = correlated_values(&nominals, &covariance)
                .map_err(|error| format!("correlated inputs: {error:?}"))?;
            let result = evaluate_core(&case["expression"], &inputs)?;
            if records {
                case_records(
                    case,
                    &nominals,
                    &covariance,
                    &inputs,
                    &result,
                    &mut identity,
                )?;
                count += 5;
                continue;
            }
            let values: Vec<_> = core::iter::once(result.clone()).chain(inputs).collect();
            let matrix: Vec<_> = covariance_matrix(&values)
                .into_iter()
                .flatten()
                .map(bits)
                .collect();
            writeln!(
                std::io::stdout(),
                "{}",
                json!({
                    "file": file, "id": case["id"], "nominal": bits(result.nominal()),
                    "std_dev": bits(result.std_dev()), "matrix": matrix,
                })
            )?;
        }
    }
    if records {
        writeln!(std::io::stdout(), "END {count}")?;
        return Ok(());
    }
    monte_carlo_results()
}

fn input(nominal: f64, std_dev: f64) -> Outcome<Uncertain> {
    Uncertain::new(nominal, std_dev).map_err(|error| format!("input: {error:?}").into())
}

fn monte_carlo_results() -> Outcome<()> {
    let mut linear = vec![input(2.0, 0.3)?];
    linear.extend(
        correlated_values(&[1.0, -0.5], &[vec![0.04, 0.012], vec![0.012, 0.09]])
            .map_err(|error| format!("correlated inputs: {error:?}"))?,
    );
    let linear_fn = |v: &[f64]| match v {
        &[a, b, c] => 3.0 * a - 2.0 * b + 0.5 * c + 1.0,
        _ => f64::NAN,
    };
    let exp = [input(1.0, 0.5)?];
    let sin_times = [input(1.0, 0.2)?, input(-3.0, 1.5)?];
    let exp_fn = |v: &[f64]| v.first().map_or(f64::NAN, |x| libm::exp(*x));
    let sin_fn = |v: &[f64]| match v {
        &[a, b] => libm::sin(a) * b,
        _ => f64::NAN,
    };
    let seed = 20_261_129;
    for (name, result) in [
        ("linear", monte_carlo(&linear, linear_fn, 20_000, seed)),
        ("exp", monte_carlo(&exp, exp_fn, 20_000, seed)),
        ("sin_times", monte_carlo(&sin_times, sin_fn, 20_000, seed)),
        ("no_samples", monte_carlo(&linear, linear_fn, 0, seed)),
    ] {
        writeln!(
            std::io::stdout(),
            "{}",
            json!({
                "mc": name, "samples": result.samples, "seed": seed.to_string(),
                "mean": bits(result.mean), "std_dev": bits(result.std_dev),
                "low": bits(result.low), "high": bits(result.high),
            })
        )?;
    }
    Ok(())
}
