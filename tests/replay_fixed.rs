//! Replays the arithmetic and math fixtures with at most 4 inputs through
//! `UncertainN<f64, 4>` and `UncertainN<f32, 4>`. Needs no `alloc` feature.
//!
//! f64: the tolerances of the fixture headers, the route X skips and the U4
//! endpoints, as `tests/replay_arith.rs` and `tests/replay_math.rs` use them.
//!
//! f32 rule (docs/f32.md), against route O: a case is in scope when its inputs, its
//! covariance entries and its route O components are zero or normal f32 numbers, and
//! `UncertainN<f64, 4>` on the inputs rounded to f32 gives finite components. Each
//! component c32 with route O value e and rounded-input f64 value c64 must satisfy
//! |c32 - e| / s <= |c64 - e| / s + F * `f32::EPSILON`, with s = |e| (1 when e = 0) and
//! F the "f32 rule factor" of docs/f32.md. U4 endpoints must give a NaN deviation.
use ricemath_uncertain::UncertainN;
use serde_json::Value;

const COMPONENTS: [&str; 5] = ["nominal", "std_dev", "d0", "d1", "d2"];

fn load(kind: &str, route: &str) -> (Value, Vec<Value>, Vec<Value>) {
    let root = env!("CARGO_MANIFEST_DIR");
    let read = |path: String| std::fs::read_to_string(path).expect("committed fixture");
    let cases: Value =
        serde_json::from_str(&read(format!("{root}/tools/oracle/cases_{kind}.json"))).unwrap();
    let rows = read(format!("{root}/tests/fixtures/{kind}_{route}.jsonl"));
    let mut rows = rows.lines().map(|line| serde_json::from_str(line).unwrap());
    let header = rows.next().unwrap();
    (
        header,
        cases["cases"].as_array().unwrap().clone(),
        rows.collect(),
    )
}

fn floats(value: &Value) -> Vec<f64> {
    let values = value.as_array().unwrap().iter();
    values.map(|v| v.as_f64().unwrap()).collect()
}

fn expected(row: &Value) -> Vec<f64> {
    let parts = [&row["nominal"], &row["std_dev"]].into_iter();
    let parts = parts.chain(row["derivatives"].as_array().unwrap());
    parts
        .map(|v| v.as_str().unwrap().parse().unwrap())
        .collect()
}

macro_rules! unary_ops {
    ($a:ident, $op:ident; $($name:ident)+) => {$(
        if $op == stringify!($name) {
            return $a.$name();
        }
    )+};
}

macro_rules! replay_type {
    ($eval:ident, $components:ident, $t:ty) => {
        fn $eval(
            node: &Value,
            inputs: &[UncertainN<$t, 4>],
            conv: fn(f64) -> $t,
        ) -> UncertainN<$t, 4> {
            if let Some(index) = node["input"].as_u64() {
                let index = usize::try_from(index).expect("input index");
                return inputs[index];
            }
            if let Some(constant) = node["constant"].as_f64() {
                return UncertainN::exact(conv(constant));
            }
            let args = node["args"].as_array().unwrap();
            let a = $eval(&args[0], inputs, conv);
            let b = || $eval(&args[1], inputs, conv);
            let op = node["op"].as_str().unwrap();
            unary_ops!(a, op; exp exp2 exp_m1 ln ln_1p log10 log2 sqrt cbrt sin cos tan asin acos
                atan sinh cosh tanh asinh acosh atanh abs erf erfc gamma);
            match op {
                "neg" => -a,
                "add" => a + b(),
                "sub" => a - b(),
                "mul" => a * b(),
                "div" => a / b(),
                "log" => a.log(b().nominal()),
                "powi" => a.powi(args[1]["constant"].as_i64().unwrap().try_into().unwrap()),
                "powf" => a.powf(b().nominal()),
                "pow" => a.pow(b()),
                "atan2" => a.atan2(b()),
                "hypot" => a.hypot(b()),
                op => panic!("unknown operation {op}"),
            }
        }

        /// [nominal, `std_dev`, d0, ..] with correlated inputs, then unit inputs for the partials.
        fn $components(case: &Value, conv: fn(f64) -> $t) -> Vec<f64> {
            let nominals = floats(&case["nominals"]);
            let (mut nom, mut cov) = ([conv(0.0); 4], [[conv(0.0); 4]; 4]);
            for (i, row) in case["covariance"].as_array().unwrap().iter().enumerate() {
                nom[i] = conv(nominals[i]);
                for (j, value) in floats(row).into_iter().enumerate() {
                    cov[i][j] = conv(value);
                }
            }
            let inputs = UncertainN::correlated(nom, cov).expect("valid covariance");
            let value = $eval(&case["expression"], &inputs, conv);
            let units: Vec<_> = (0..nominals.len())
                .map(|i| UncertainN::input(i, nom[i], conv(1.0)).unwrap())
                .collect();
            let partials =
                $eval(&case["expression"], &units, conv).derivatives()[..units.len()].to_vec();
            let mut out = vec![f64::from(value.nominal()), f64::from(value.std_dev())];
            out.extend(partials.into_iter().map(f64::from));
            out
        }
    };
}
replay_type!(eval_f64, components_f64, f64);
replay_type!(eval_f32, components_f32, f32);

fn scaled_error(actual: f64, expected: f64) -> f64 {
    let scale = if expected == 0.0 { 1.0 } else { expected.abs() };
    (actual - expected).abs() / scale
}

/// Cases with at most 4 inputs, with the tolerance of their header.
fn small_cases(kind: &str, route: &str) -> Vec<(Value, Value, f64)> {
    let (header, cases, rows) = load(kind, route);
    assert_eq!(cases.len(), rows.len());
    let cases = cases.into_iter().zip(rows);
    let cases = cases.filter(|(case, _)| case["nominals"].as_array().unwrap().len() <= 4);
    let tolerance = |case: &Value| {
        let function = case["function"].as_str().unwrap_or("");
        let by_function = header["tolerance_rel_by_function"][function].as_f64();
        by_function.unwrap_or_else(|| header["tolerance_rel"].as_f64().unwrap())
    };
    let with_tolerance = |(case, row): (Value, Value)| {
        let tolerance = tolerance(&case);
        (case, row, tolerance)
    };
    cases.map(with_tolerance).collect()
}

#[test]
fn replay_f64_routes_x_and_o() {
    for (kind, route) in [("arith", "x"), ("arith", "o"), ("math", "x"), ("math", "o")] {
        let (mut maximum, mut endpoints, mut skipped) = (0.0_f64, 0, 0);
        let cases = small_cases(kind, route);
        for (case, row, tolerance) in &cases {
            assert_eq!(case["id"], row["id"]);
            let actual = components_f64(case, |v| v);
            let context = format!("{kind} route {route} case {}", case["id"]);
            let mut check = |a: f64, e: &Value| {
                let e: f64 = e.as_str().unwrap().parse().unwrap();
                if !e.is_finite() {
                    assert!(
                        (a.is_nan() && e.is_nan()) || a.to_bits() == e.to_bits(),
                        "{context}: {a} != {e}"
                    );
                    return;
                }
                let error = scaled_error(a, e);
                assert!(
                    a.is_finite() && error <= *tolerance,
                    "{context}: {a} != {e}, error {error:e}"
                );
                maximum = maximum.max(error);
            };
            if case["undefined_derivative"] == true {
                // U4: NaN deviation; route O keeps the nominal value.
                endpoints += 1;
                assert!(actual[1].is_nan(), "{context}: U4 deviation");
                if route == "o" {
                    check(actual[0], &row["nominal"]);
                }
                continue;
            }
            let parts = [&row["nominal"], &row["std_dev"]].into_iter();
            let parts = parts.chain(row["derivatives"].as_array().unwrap());
            for (index, (a, e)) in actual.into_iter().zip(parts).enumerate() {
                if row["x_skip"].get(COMPONENTS[index]).is_some() {
                    skipped += 1;
                } else {
                    check(a, e);
                }
            }
        }
        println!(
            "f64 {kind} route {route}: {} cases, maximum scaled error {maximum:e}, U4 endpoints {endpoints}, route X skips {skipped}",
            cases.len()
        );
    }
}

fn f32_rule_factor() -> f64 {
    let spec = include_str!("../docs/f32.md");
    let text = spec.split("f32 rule factor ").nth(1).unwrap();
    text.split_whitespace().next().unwrap().parse().unwrap()
}

#[test]
fn replay_f32_route_o() {
    let (factor, epsilon) = (f32_rule_factor(), f64::from(f32::EPSILON));
    let normal = |v: &f64| {
        *v == 0.0 || (f64::from(f32::MIN_POSITIVE)..=f64::from(f32::MAX)).contains(&v.abs())
    };
    for kind in ["arith", "math"] {
        let (mut replayed, mut out_of_scope, mut endpoints) = (0, 0, 0);
        let (mut maximum, mut excess) = ((0.0_f64, 0), (0.0_f64, 0));
        for (case, row, _) in small_cases(kind, "o") {
            let inputs = floats(&case["nominals"]);
            let covariance = case["covariance"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(floats);
            if !inputs.iter().copied().chain(covariance).all(|v| normal(&v)) {
                out_of_scope += 1;
                continue;
            }
            let actual = components_f32(&case, <f32 as num_core::Scalar>::from_f64);
            let context = format!("f32 {kind} case {}", case["id"]);
            if case["undefined_derivative"] == true {
                endpoints += 1;
                assert!(actual[1].is_nan(), "{context}: U4 deviation");
                continue;
            }
            let rounded =
                components_f64(&case, |v| f64::from(<f32 as num_core::Scalar>::from_f64(v)));
            let expected = expected(&row);
            if !expected.iter().all(normal) || !rounded.iter().all(|v| v.is_finite()) {
                out_of_scope += 1;
                continue;
            }
            replayed += 1;
            for ((a, r), e) in actual.iter().zip(&rounded).zip(&expected) {
                let (error, input_error) = (scaled_error(*a, *e), scaled_error(*r, *e));
                assert!(
                    error <= input_error + factor * epsilon,
                    "{context}: {a} != {e}, error {error:e}, rounded-input error {input_error:e}"
                );
                let id = case["id"].as_u64().unwrap();
                for (best, value) in [
                    (&mut maximum, error),
                    (&mut excess, (error - input_error) / epsilon),
                ] {
                    if value > best.0 {
                        *best = (value, id);
                    }
                }
            }
        }
        println!(
            "f32 {kind}: {replayed} cases replayed, {out_of_scope} out of f32 scope, U4 endpoints {endpoints}, maximum scaled error {:e} (case {}), maximum excess over rounded inputs {:.2} f32::EPSILON (case {})",
            maximum.0, maximum.1, excess.0, excess.1
        );
    }
}

#[test]
fn inputs_covariance_and_correlation() {
    let x = UncertainN::<f64, 3>::input(0, 3.0, 0.4).unwrap();
    let y = UncertainN::<f64, 3>::input(1, 4.0, 0.3).unwrap();
    for (index, sigma) in [(3, 1.0), (0, -1.0), (0, f64::NAN)] {
        assert!(UncertainN::<f64, 3>::input(index, 1.0, sigma).is_none());
    }
    let zero = x - x;
    assert_eq!((zero.nominal(), zero.std_dev()), (0.0, 0.0));
    let (sum, product) = (x + y, 2.0 * x * y);
    assert_eq!(sum.std_dev(), libm::hypot(0.4, 0.3));
    assert_eq!(x.covariance(&sum), x.variance());
    let half = (sum.variance() - x.variance() - y.variance()) / 2.0;
    assert!((x.covariance(&y) - half).abs() < 1e-15);
    assert_eq!((x.correlation(&-x), x.covariance(&y)), (-1.0, 0.0));
    assert!(x.correlation(&UncertainN::exact(1.0)).is_nan());
    assert!((product.correlation(&product) - 1.0).abs() < 1e-15);
    let mut z = x;
    z *= y;
    z -= 1.0;
    assert_eq!(z, x * y - 1.0);
    let x32 = UncertainN::<f32, 1>::input(0, 2.0, 0.5).unwrap();
    assert_eq!((x32 - x32).std_dev(), 0.0);
    assert_eq!((x32 / x32).nominal(), 1.0);
    assert_eq!((3.0 - x32).std_dev(), 0.5);
}

#[test]
fn correlated_rejects_invalid_matrices() {
    let ok = [[4.0, 2.0], [2.0, 1.0]];
    let [a, b] = UncertainN::<f64, 2>::correlated([1.0, 2.0], ok).unwrap();
    assert_eq!(
        (a.std_dev(), b.std_dev(), a.correlation(&b)),
        (2.0, 1.0, 1.0)
    );
    let bad = [
        [[1.0, 0.5], [0.4, 1.0]],
        [[1.0, 2.0], [2.0, 1.0]],
        [[f64::NAN, 0.0], [0.0, 1.0]],
    ];
    for cov in bad {
        assert!(UncertainN::<f64, 2>::correlated([0.0; 2], cov).is_none());
    }
    let singular = [[1.0_f32, 2.0], [2.0, 4.0]];
    assert!(UncertainN::<f32, 2>::correlated([0.0; 2], singular).is_some());
}
