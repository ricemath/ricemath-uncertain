//! Replay all oracle cases through the exported C boundary and the core.
use ricemath_uncertain::{Uncertain, correlated_values, covariance_matrix};
use ricemath_uncertain_capi::*;
use serde_json::Value;
use std::collections::BTreeSet;

type Outcome<T> = Result<T, Box<dyn core::error::Error + Send + Sync>>;
type Unary = unsafe extern "C" fn(*const RmUncertain, *mut *mut RmUncertain) -> i32;

struct Handle(*mut RmUncertain);
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: this wrapper uniquely owns the live handle.
        unsafe { rm_uncertain_free(self.0) };
    }
}
macro_rules! call {
    ($function:ident($($arg:expr),* $(,)?)) => {{
        let mut out = Default::default();
        // SAFETY: inputs are live owned handles or readable arrays; out is writable.
        assert_eq!(unsafe { $function($($arg,)* &mut out) }, RM_UNCERTAIN_OK);
        out
    }};
}
fn parameters(case: &Value) -> Outcome<(Vec<f64>, Vec<Vec<f64>>)> {
    Ok((
        serde_json::from_value(case["nominals"].clone())?,
        serde_json::from_value(case["covariance"].clone())?,
    ))
}

fn c_inputs(nominals: &[f64], covariance: &[Vec<f64>]) -> Vec<Handle> {
    let matrix: Vec<_> = covariance.iter().flatten().copied().collect();
    let mut out = vec![core::ptr::null_mut(); nominals.len()];
    assert_eq!(
        // SAFETY: input arrays have n and n*n entries; out has n writable slots.
        unsafe {
            rm_uncertain_correlated_values(
                nominals.as_ptr(),
                matrix.as_ptr(),
                nominals.len(),
                out.as_mut_ptr(),
            )
        },
        RM_UNCERTAIN_OK
    );
    out.into_iter().map(Handle).collect()
}
fn same_bits(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}
fn evaluate_c(node: &Value, inputs: &[Handle]) -> Outcome<Handle> {
    if let Some(i) = node["input"].as_u64() {
        let input = inputs.get(usize::try_from(i)?).ok_or("input index")?;
        return Ok(Handle(call!(rm_uncertain_clone(input.0))));
    }
    if let Some(value) = node["constant"].as_f64() {
        return Ok(Handle(call!(rm_uncertain_exact(value))));
    }
    let args = node["args"].as_array().ok_or("arguments")?;
    let left = evaluate_c(args.first().ok_or("first argument")?, inputs)?;
    let op = node["op"].as_str().ok_or("operation name")?;
    let unary: Option<Unary> = match op {
        "neg" => Some(rm_uncertain_neg),
        "exp" => Some(rm_uncertain_exp),
        "exp2" => Some(rm_uncertain_exp2),
        "exp_m1" => Some(rm_uncertain_exp_m1),
        "ln" => Some(rm_uncertain_ln),
        "ln_1p" => Some(rm_uncertain_ln_1p),
        "log10" => Some(rm_uncertain_log10),
        "log2" => Some(rm_uncertain_log2),
        "sqrt" => Some(rm_uncertain_sqrt),
        "cbrt" => Some(rm_uncertain_cbrt),
        "sin" => Some(rm_uncertain_sin),
        "cos" => Some(rm_uncertain_cos),
        "tan" => Some(rm_uncertain_tan),
        "asin" => Some(rm_uncertain_asin),
        "acos" => Some(rm_uncertain_acos),
        "atan" => Some(rm_uncertain_atan),
        "sinh" => Some(rm_uncertain_sinh),
        "cosh" => Some(rm_uncertain_cosh),
        "tanh" => Some(rm_uncertain_tanh),
        "asinh" => Some(rm_uncertain_asinh),
        "acosh" => Some(rm_uncertain_acosh),
        "atanh" => Some(rm_uncertain_atanh),
        "abs" => Some(rm_uncertain_abs),
        "erf" => Some(rm_uncertain_erf),
        "erfc" => Some(rm_uncertain_erfc),
        "gamma" => Some(rm_uncertain_gamma),
        _ => None,
    };
    if let Some(function) = unary {
        return Ok(Handle(call!(function(left.0))));
    }
    let second = args.get(1).ok_or("second argument")?;
    let right = evaluate_c(second, inputs)?;
    let scalar = call!(rm_uncertain_nominal(right.0));
    Ok(Handle(match op {
        "add" => call!(rm_uncertain_add(left.0, right.0)),
        "sub" => call!(rm_uncertain_sub(left.0, right.0)),
        "mul" => call!(rm_uncertain_mul(left.0, right.0)),
        "div" => call!(rm_uncertain_div(left.0, right.0)),
        "log" => call!(rm_uncertain_log(left.0, scalar)),
        "powf" => call!(rm_uncertain_powf(left.0, scalar)),
        "powi" => call!(rm_uncertain_powi(
            left.0,
            second["constant"]
                .as_i64()
                .ok_or("integer exponent")?
                .try_into()?
        )),
        "pow" => call!(rm_uncertain_pow(left.0, right.0)),
        "atan2" => call!(rm_uncertain_atan2(left.0, right.0)),
        "hypot" => call!(rm_uncertain_hypot(left.0, right.0)),
        _ => return Err(format!("unknown operation {op}").into()),
    }))
}

fn evaluate_core(
    node: &Value,
    inputs: &[Uncertain],
    seen: &mut BTreeSet<String>,
) -> Outcome<Uncertain> {
    if let Some(i) = node["input"].as_u64() {
        seen.insert("input".into());
        let input = inputs.get(usize::try_from(i)?);
        return Ok(input.ok_or("input index")?.clone());
    }
    if let Some(value) = node["constant"].as_f64() {
        seen.insert("constant".into());
        return Ok(Uncertain::exact(value));
    }
    let args = node["args"].as_array().ok_or("arguments")?;
    let left = evaluate_core(args.first().ok_or("first argument")?, inputs, seen)?;
    let op = node["op"].as_str().ok_or("operation name")?;
    seen.insert(op.into());
    if let Some(value) = unary_core(op, &left) {
        return Ok(value);
    }
    let second = args.get(1).ok_or("second argument")?;
    let right = evaluate_core(second, inputs, seen)?;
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
#[test]
fn replay_all_cases_matches_core_bits() -> Outcome<()> {
    let mut differences = Vec::new();
    let mut seen = BTreeSet::new();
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
        let cases = data["cases"].as_array().unwrap();
        assert!(!cases.is_empty(), "{file}");
        for case in cases {
            let (nominals, covariance) = parameters(case)?;
            let inputs = correlated_values(&nominals, &covariance).unwrap();
            let c_inputs = c_inputs(&nominals, &covariance);
            let expected = evaluate_core(&case["expression"], &inputs, &mut seen)?;
            let actual = evaluate_c(&case["expression"], &c_inputs)?;
            let mut check = |quantity: String, actual, expected| {
                if !same_bits(actual, expected) {
                    differences.push(format!(
                        "{file}, case {}, {quantity}: {actual:?} != {expected:?}",
                        case["id"]
                    ));
                }
            };
            check(
                "nominal".into(),
                call!(rm_uncertain_nominal(actual.0)),
                expected.nominal(),
            );
            check(
                "std_dev".into(),
                call!(rm_uncertain_std_dev(actual.0)),
                expected.std_dev(),
            );
            let handles: Vec<_> = core::iter::once(actual.0)
                .chain(c_inputs.iter().map(|input| input.0))
                .collect();
            let core_values: Vec<_> = core::iter::once(expected.clone())
                .chain(inputs.iter().cloned())
                .collect();
            let n = handles.len();
            let mut matrix = vec![0.0; n * n];
            assert_eq!(
                // SAFETY: handles are live; matrix contains n*n writable entries.
                unsafe { rm_uncertain_covariance_matrix(handles.as_ptr(), n, matrix.as_mut_ptr()) },
                RM_UNCERTAIN_OK
            );
            for (i, row) in covariance_matrix(&core_values).iter().enumerate() {
                for (j, &entry) in row.iter().enumerate() {
                    let actual = *matrix.get(i * n + j).ok_or("matrix index")?;
                    check(format!("matrix[{i}][{j}]"), actual, entry);
                }
            }
            for (i, (c_input, input)) in c_inputs.iter().zip(&inputs).enumerate() {
                check(
                    format!("covariance[{i}]"),
                    call!(rm_uncertain_covariance(actual.0, c_input.0)),
                    ricemath_uncertain::covariance(&expected, input),
                );
            }
        }
        println!("{file}: {} cases replayed", cases.len());
    }
    for op in "input constant neg exp exp2 exp_m1 ln ln_1p log10 log2 sqrt cbrt sin cos tan asin acos atan sinh cosh tanh asinh acosh atanh abs erf erfc gamma add sub mul div log powi powf pow atan2 hypot".split_whitespace() {
        assert!(seen.contains(op), "operation has no replay case: {op}");
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
    Ok(())
}
