//! `rm_uncertain_derivative` against the oracle routes O and X and the core.
use ricemath_uncertain::{Uncertain, correlated_values};
use ricemath_uncertain_capi::*;
use serde_json::Value;

type R<T> = Result<T, Box<dyn std::error::Error>>;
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
fn evaluate_c(node: &Value, inputs: &[Handle]) -> Handle {
    if let Some(i) = node["input"].as_u64() {
        return Handle(call!(rm_uncertain_clone(inputs[i as usize].0)));
    }
    if let Some(value) = node["constant"].as_f64() {
        return Handle(call!(rm_uncertain_exact(value)));
    }
    let args = node["args"].as_array().unwrap();
    let left = evaluate_c(&args[0], inputs);
    let op = node["op"].as_str().unwrap();
    type Unary = unsafe extern "C" fn(*const RmUncertain, *mut *mut RmUncertain) -> i32;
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
        return Handle(call!(function(left.0)));
    }
    let right = evaluate_c(&args[1], inputs);
    let scalar = call!(rm_uncertain_nominal(right.0));
    Handle(match op {
        "add" => call!(rm_uncertain_add(left.0, right.0)),
        "sub" => call!(rm_uncertain_sub(left.0, right.0)),
        "mul" => call!(rm_uncertain_mul(left.0, right.0)),
        "div" => call!(rm_uncertain_div(left.0, right.0)),
        "log" => call!(rm_uncertain_log(left.0, scalar)),
        "powf" => call!(rm_uncertain_powf(left.0, scalar)),
        "powi" => call!(rm_uncertain_powi(
            left.0,
            args[1]["constant"].as_i64().unwrap().try_into().unwrap()
        )),
        "pow" => call!(rm_uncertain_pow(left.0, right.0)),
        "atan2" => call!(rm_uncertain_atan2(left.0, right.0)),
        "hypot" => call!(rm_uncertain_hypot(left.0, right.0)),
        _ => panic!("unknown operation {op}"),
    })
}
fn core_derivative(value: &Uncertain, input: &Uncertain) -> f64 {
    let (id, d) = input.derivatives().next().unwrap();
    value
        .derivatives()
        .find(|(key, _)| *key == id)
        .map_or(0.0, |(_, partial)| partial)
        / d
}
fn rows(source: &str) -> (Value, Vec<Value>) {
    let mut lines = source.lines();
    let header = serde_json::from_str(lines.next().unwrap()).unwrap();
    (
        header,
        lines.map(|l| serde_json::from_str(l).unwrap()).collect(),
    )
}
fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}
fn close(actual: f64, expected: &Value, tolerance: f64) -> bool {
    let expected: f64 = expected.as_str().unwrap().parse().unwrap();
    if !expected.is_finite() {
        return if expected.is_nan() {
            actual.is_nan()
        } else {
            actual == expected
        };
    }
    let scale = if expected == 0.0 { 1.0 } else { expected.abs() };
    actual.is_finite() && (actual - expected).abs() / scale <= tolerance
}

#[test]
fn diagonal_cases_match_routes_o_x_and_core() {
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
        let data: Value = serde_json::from_str(cases).unwrap();
        let (o_header, o_rows) = rows(o);
        let (x_header, x_rows) = rows(x);
        for (index, case) in data["cases"].as_array().unwrap().iter().enumerate() {
            let nominals: Vec<f64> = serde_json::from_value(case["nominals"].clone()).unwrap();
            let covariance: Vec<Vec<f64>> =
                serde_json::from_value(case["covariance"].clone()).unwrap();
            let n = nominals.len();
            let diagonal = (0..n).all(|i| (0..n).all(|j| i == j || covariance[i][j] == 0.0));
            // Zero-deviation inputs carry no sensitivity; they are status 10 below.
            if !diagonal || (0..n).any(|i| covariance[i][i] == 0.0) {
                continue;
            }
            let inputs = c_inputs(&nominals, &covariance);
            let value = evaluate_c(&case["expression"], &inputs);
            let (o_row, x_row) = (&o_rows[index], &x_rows[index]);
            if case["undefined_derivative"] == true
                || o_row["o_outcome"].as_str().is_some_and(|s| s != "values")
            {
                continue;
            }
            let tol_o = o_header["tolerance_rel_by_function"]
                [case["function"].as_str().unwrap_or("")]
            .as_f64()
            .unwrap_or_else(|| o_header["tolerance_rel"].as_f64().unwrap());
            let tol_x = x_header["tolerance_rel_by_function"]
                [case["function"].as_str().unwrap_or("")]
            .as_f64()
            .unwrap_or_else(|| x_header["tolerance_rel"].as_f64().unwrap());
            for (i, input) in inputs.iter().enumerate() {
                let (status, got) = derivative(&value, input);
                assert_eq!(status, RM_UNCERTAIN_OK, "case {index} input {i}");
                checked += 1;
                if !close(got, &o_row["derivatives"][i], tol_o) {
                    errors.push(format!("{index} d{i} route O: {got:e}"));
                }
                let skipped = x_row["x_skip"].get(format!("d{i}")).is_some()
                    || x_row["x_outcome"].as_str().is_some_and(|s| s != "values");
                if !skipped && !close(got, &x_row["derivatives"][i], tol_x) {
                    errors.push(format!("{index} d{i} route X: {got:e}"));
                }
            }
        }
    }
    assert!(checked > 1000, "too few checks: {checked}");
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn bit_equal_to_core_chain_rule() {
    let covariance = vec![vec![0.16, 0.0], vec![0.0, 0.09]];
    let cx = c_inputs(&[3.0, 2.0], &covariance);
    let cx_core = correlated_values(&[3.0, 2.0], &covariance).unwrap();
    let expr = serde_json::json!({"op": "add", "args": [
        {"op": "sin", "args": [{"op": "mul", "args": [{"input": 0}, {"input": 1}]}]},
        {"op": "exp", "args": [{"input": 0}]}]});
    let value = evaluate_c(&expr, &cx);
    let core_value = (cx_core[0].clone() * cx_core[1].clone()).sin() + cx_core[0].clone().exp();
    for i in 0..2 {
        let (status, got) = derivative(&value, &cx[i]);
        assert_eq!(status, RM_UNCERTAIN_OK);
        assert!(same(got, core_derivative(&core_value, &cx_core[i])));
    }
    // Plain `Uncertain::new` inputs have d = 1, so the entry is the derivative itself.
    let hx = Handle(call!(rm_uncertain_new(3.0, 0.4)));
    let (status, got) = derivative(&hx, &hx);
    assert_eq!((status, got), (RM_UNCERTAIN_OK, 1.0));
}

#[test]
fn not_an_input_null_and_unchanged_output() {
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
    let cov = vec![vec![1.0, 0.5], vec![0.5, 1.0]];
    let set = c_inputs(&[1.0, 2.0], &cov);
    assert_eq!(
        derivative(&set[0], &set[1]),
        (RM_UNCERTAIN_NOT_AN_INPUT, -12345.0)
    );
    assert_eq!(
        derivative(&set[1], &set[1]),
        (RM_UNCERTAIN_NOT_AN_INPUT, -12345.0)
    );
    // A value without a pair for the input gives zero.
    assert_eq!(derivative(&y, &x), (RM_UNCERTAIN_OK, 0.0));
    let mut out = 5.0;
    unsafe {
        assert_eq!(
            rm_uncertain_derivative(core::ptr::null(), x.0, &raw mut out),
            RM_UNCERTAIN_NULL_POINTER
        );
        assert_eq!(
            rm_uncertain_derivative(x.0, core::ptr::null(), &raw mut out),
            RM_UNCERTAIN_NULL_POINTER
        );
        assert_eq!(
            rm_uncertain_derivative(x.0, x.0, core::ptr::null_mut()),
            RM_UNCERTAIN_NULL_POINTER
        );
    }
    assert_eq!(out, 5.0);
}
