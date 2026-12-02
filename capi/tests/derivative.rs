//! `rm_uncertain_derivative` against the oracle routes O and X and the core.
use ricemath_uncertain::{Uncertain, correlated_values};
use ricemath_uncertain_capi::*;
use serde_json::Value;

type R<T> = Result<T, Box<dyn core::error::Error>>;
fn some<T>(option: Option<T>) -> R<T> {
    option.ok_or_else(|| "missing value".into())
}
fn at(items: &[Handle], i: usize) -> R<&Handle> {
    some(items.get(i))
}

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
        let status = unsafe { $function($($arg,)* &raw mut out) };
        assert_eq!(status, RM_UNCERTAIN_OK);
        out
    }};
}
fn derivative(value: &Handle, input: &Handle) -> (i32, f64) {
    let mut out = -12345.0;
    // SAFETY: both handles are live; out is writable.
    let status = unsafe { rm_uncertain_derivative(value.0, input.0, &raw mut out) };
    (status, out)
}
fn c_inputs(nominals: &[f64], covariance: &[Vec<f64>]) -> Vec<Handle> {
    let matrix: Vec<_> = covariance.iter().flatten().copied().collect();
    let mut out = vec![core::ptr::null_mut(); nominals.len()];
    // SAFETY: input arrays have n and n*n entries; out has n writable slots.
    let status = unsafe {
        rm_uncertain_correlated_values(
            nominals.as_ptr(),
            matrix.as_ptr(),
            nominals.len(),
            out.as_mut_ptr(),
        )
    };
    assert_eq!(status, RM_UNCERTAIN_OK);
    out.into_iter().map(Handle).collect()
}
type Unary = unsafe extern "C" fn(*const RmUncertain, *mut *mut RmUncertain) -> i32;
fn evaluate_c(node: &Value, inputs: &[Handle]) -> R<Handle> {
    if let Some(i) = node["input"].as_u64() {
        return Ok(Handle(call!(rm_uncertain_clone(
            at(inputs, usize::try_from(i)?)?.0
        ))));
    }
    if let Some(value) = node["constant"].as_f64() {
        return Ok(Handle(call!(rm_uncertain_exact(value))));
    }
    let args = some(node["args"].as_array())?;
    let left = evaluate_c(some(args.first())?, inputs)?;
    let op = some(node["op"].as_str())?;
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
    let right = evaluate_c(some(args.get(1))?, inputs)?;
    let scalar = call!(rm_uncertain_nominal(right.0));
    let exponent = || -> R<i32> { Ok(some(some(args.get(1))?["constant"].as_i64())?.try_into()?) };
    Ok(Handle(match op {
        "add" => call!(rm_uncertain_add(left.0, right.0)),
        "sub" => call!(rm_uncertain_sub(left.0, right.0)),
        "mul" => call!(rm_uncertain_mul(left.0, right.0)),
        "div" => call!(rm_uncertain_div(left.0, right.0)),
        "log" => call!(rm_uncertain_log(left.0, scalar)),
        "powf" => call!(rm_uncertain_powf(left.0, scalar)),
        "powi" => call!(rm_uncertain_powi(left.0, exponent()?)),
        "pow" => call!(rm_uncertain_pow(left.0, right.0)),
        "atan2" => call!(rm_uncertain_atan2(left.0, right.0)),
        "hypot" => call!(rm_uncertain_hypot(left.0, right.0)),
        _ => return Err(format!("unknown operation {op}").into()),
    }))
}
fn core_derivative(value: &Uncertain, input: &Uncertain) -> R<f64> {
    let (id, d) = some(input.derivatives().next())?;
    let partial = value
        .derivatives()
        .find(|(key, _)| *key == id)
        .map_or(0.0, |(_, partial)| partial);
    Ok(partial / d)
}
fn rows(source: &str) -> R<(Value, Vec<Value>)> {
    let mut lines = source.lines();
    let header = serde_json::from_str(some(lines.next())?)?;
    let body: Result<Vec<Value>, _> = lines.map(serde_json::from_str).collect();
    Ok((header, body?))
}
fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}
fn close(actual: f64, expected: &Value, tolerance: f64) -> R<bool> {
    let expected: f64 = some(expected.as_str())?.parse()?;
    if !expected.is_finite() {
        return Ok(same(actual, expected) || actual.to_bits() == expected.to_bits());
    }
    let scale = if expected.to_bits() == 0 {
        1.0
    } else {
        expected.abs()
    };
    Ok(actual.is_finite() && (actual - expected).abs() / scale <= tolerance)
}
fn tolerance(header: &Value, case: &Value) -> R<f64> {
    let by_function = case["function"]
        .as_str()
        .and_then(|name| header["tolerance_rel_by_function"].get(name)?.as_f64());
    some(by_function.or_else(|| header["tolerance_rel"].as_f64()))
}

#[test]
fn diagonal_cases_match_routes_o_x_and_core() -> R<()> {
    let sets = [
        (
            include_str!("../../tools/oracle/cases_arith.json"),
            include_str!("../../tests/fixtures/arith_o.jsonl"),
            include_str!("../../tests/fixtures/arith_x.jsonl"),
        ),
        (
            include_str!("../../tools/oracle/cases_math.json"),
            include_str!("../../tests/fixtures/math_o.jsonl"),
            include_str!("../../tests/fixtures/math_x.jsonl"),
        ),
    ];
    let (mut checked, mut errors) = (0_usize, Vec::new());
    for (cases, o, x) in sets {
        let data: Value = serde_json::from_str(cases)?;
        let (o_header, o_rows) = rows(o)?;
        let (x_header, x_rows) = rows(x)?;
        for (index, case) in some(data["cases"].as_array())?.iter().enumerate() {
            let nominals: Vec<f64> = serde_json::from_value(case["nominals"].clone())?;
            let covariance: Vec<Vec<f64>> = serde_json::from_value(case["covariance"].clone())?;
            let entry = |i: usize, j: usize| covariance.get(i).and_then(|row| row.get(j)).copied();
            let n = nominals.len();
            // Zero-deviation inputs carry no sensitivity; they are status 10 elsewhere.
            let usable = (0..n).all(|i| {
                (0..n).all(|j| {
                    let v = entry(i, j).unwrap_or(1.0);
                    if i == j {
                        v != 0.0
                    } else {
                        v.to_bits() << 1 == 0
                    }
                })
            });
            let (o_row, x_row) = (some(o_rows.get(index))?, some(x_rows.get(index))?);
            let o_values = o_row["o_outcome"].as_str().is_none_or(|s| s == "values");
            if !usable || case["undefined_derivative"] == true || !o_values {
                continue;
            }
            let inputs = c_inputs(&nominals, &covariance);
            let value = evaluate_c(&case["expression"], &inputs)?;
            let (tol_o, tol_x) = (tolerance(&o_header, case)?, tolerance(&x_header, case)?);
            for (i, input) in inputs.iter().enumerate() {
                let (status, got) = derivative(&value, input);
                assert_eq!(status, RM_UNCERTAIN_OK, "case {index} input {i}");
                checked += 1;
                if !close(got, &o_row["derivatives"][i], tol_o)? {
                    errors.push(format!("{index} d{i} route O: {got:e}"));
                }
                let skipped = x_row["x_skip"].get(format!("d{i}")).is_some()
                    || x_row["x_outcome"].as_str().is_some_and(|s| s != "values");
                if !skipped && !close(got, &x_row["derivatives"][i], tol_x)? {
                    errors.push(format!("{index} d{i} route X: {got:e}"));
                }
            }
        }
    }
    assert!(checked > 1000, "too few checks: {checked}");
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    Ok(())
}

#[test]
fn bit_equal_to_core_chain_rule() -> R<()> {
    let covariance = vec![vec![0.16, 0.0], vec![0.0, 0.09]];
    let cx = c_inputs(&[3.0, 2.0], &covariance);
    let core = correlated_values(&[3.0, 2.0], &covariance)?;
    let expr = serde_json::json!({"op": "add", "args": [
        {"op": "sin", "args": [{"op": "mul", "args": [{"input": 0}, {"input": 1}]}]},
        {"op": "exp", "args": [{"input": 0}]}]});
    let value = evaluate_c(&expr, &cx)?;
    let (c0, c1) = (some(core.first())?, some(core.get(1))?);
    let core_value = (c0.clone() * c1.clone()).sin() + c0.clone().exp();
    for (i, input) in cx.iter().enumerate() {
        let (status, got) = derivative(&value, input);
        assert_eq!(status, RM_UNCERTAIN_OK);
        assert!(same(got, core_derivative(&core_value, some(core.get(i))?)?));
    }
    // Plain `Uncertain::new` inputs have d = 1, so the entry is the derivative itself.
    let hx = Handle(call!(rm_uncertain_new(3.0, 0.4)));
    assert_eq!(derivative(&hx, &hx), (RM_UNCERTAIN_OK, 1.0));
    Ok(())
}

#[test]
fn not_an_input_null_and_unchanged_output() -> R<()> {
    let x = Handle(call!(rm_uncertain_new(3.0, 0.4)));
    let y = Handle(call!(rm_uncertain_new(2.0, 0.3)));
    let exact = Handle(call!(rm_uncertain_exact(7.0)));
    let sum = Handle(call!(rm_uncertain_add(x.0, y.0)));
    assert_eq!(derivative(&x, &sum), (RM_UNCERTAIN_NOT_AN_INPUT, -12345.0));
    assert_eq!(
        derivative(&x, &exact),
        (RM_UNCERTAIN_NOT_AN_INPUT, -12345.0)
    );
    // An input of a correlated, non-diagonal set depends on several inputs.
    let set = c_inputs(&[1.0, 2.0], &[vec![1.0, 0.5], vec![0.5, 1.0]]);
    let (s0, s1) = (at(&set, 0)?, at(&set, 1)?);
    assert_eq!(derivative(s0, s1), (RM_UNCERTAIN_NOT_AN_INPUT, -12345.0));
    assert_eq!(derivative(s1, s1), (RM_UNCERTAIN_NOT_AN_INPUT, -12345.0));
    // A value without a pair for the input gives zero.
    assert_eq!(derivative(&y, &x), (RM_UNCERTAIN_OK, 0.0));
    let mut out = 5.0;
    let null = core::ptr::null();
    // SAFETY: handles are live; null pointers are the case under test.
    let first = unsafe { rm_uncertain_derivative(null, x.0, &raw mut out) };
    // SAFETY: as above.
    let second = unsafe { rm_uncertain_derivative(x.0, null, &raw mut out) };
    // SAFETY: as above.
    let third = unsafe { rm_uncertain_derivative(x.0, x.0, core::ptr::null_mut()) };
    let statuses = [first, second, third];
    assert_eq!(statuses, [RM_UNCERTAIN_NULL_POINTER; 3]);
    assert!(same(out, 5.0));
    Ok(())
}
