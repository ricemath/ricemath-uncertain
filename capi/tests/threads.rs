//! Concurrent replay uses fresh, thread-local C handles for every case.
#![expect(
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    clippy::items_after_statements,
    clippy::panic,
    clippy::undocumented_unsafe_blocks,
    clippy::unwrap_used,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use ricemath_uncertain_capi::*;
use serde_json::Value;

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
fn parameters(case: &Value) -> (Vec<f64>, Vec<Vec<f64>>) {
    (
        serde_json::from_value(case["nominals"].clone()).unwrap(),
        serde_json::from_value(case["covariance"].clone()).unwrap(),
    )
}

fn c_inputs(nominals: &[f64], covariance: &[Vec<f64>]) -> Vec<Handle> {
    let matrix: Vec<_> = covariance.iter().flatten().copied().collect();
    let mut out = vec![core::ptr::null_mut(); nominals.len()];
    // SAFETY: input arrays have n and n*n entries; out has n writable slots.
    assert_eq!(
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

fn evaluate_case(case: &Value) -> [f64; 2] {
    let (nominals, covariance) = parameters(case);
    let inputs = c_inputs(&nominals, &covariance);
    let result = evaluate_c(&case["expression"], &inputs);
    [
        call!(rm_uncertain_nominal(result.0)),
        call!(rm_uncertain_std_dev(result.0)),
    ]
}
#[test]
fn concurrent_math_replay_matches_serial_bits() {
    let start = std::time::Instant::now();
    let data: Value =
        serde_json::from_str(include_str!("../../tools/oracle/cases_math.json")).unwrap();
    let cases = data["cases"].as_array().unwrap();
    assert!(cases.len() >= 4);
    let expected: Vec<_> = cases.iter().map(evaluate_case).collect();
    let barrier = std::sync::Barrier::new(4);
    std::thread::scope(|scope| {
        for thread in 0..4 {
            let (cases, expected, barrier) = (cases, &expected, &barrier);
            scope.spawn(move || {
                barrier.wait();
                for pass in 0..3 {
                    for offset in 0..cases.len() {
                        let i = (offset + thread * cases.len() / 4) % cases.len();
                        let actual = evaluate_case(&cases[i]);
                        for (quantity, (a, b)) in ["nominal", "std_dev"]
                            .into_iter()
                            .zip(actual.into_iter().zip(expected[i]))
                        {
                            assert!(
                                same_bits(a, b),
                                "thread {thread}, pass {pass}, case {}, {quantity}: {a:?} != {b:?}",
                                cases[i]["id"]
                            );
                        }
                    }
                }
            });
        }
    });
    println!(
        "{} math cases, 4 threads x 3 passes: {:.3} seconds",
        cases.len(),
        start.elapsed().as_secs_f64()
    );
}
