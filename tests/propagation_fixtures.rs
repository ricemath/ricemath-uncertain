//! Checks the saved propagation oracle data (`tests/fixtures/propagation.json`).
use serde_json::Value;

fn load() -> Value {
    let path = format!(
        "{}/tests/fixtures/propagation.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).expect("committed fixture");
    serde_json::from_str(&text).expect("valid JSON")
}

fn num(v: &Value) -> f64 {
    v.as_str().expect("number string").parse().expect("number")
}

fn case<'a>(doc: &'a Value, name: &str) -> &'a Value {
    doc["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .find(|c| c["name"] == name)
        .unwrap_or_else(|| panic!("case {name} missing"))
}

fn quad(grad_a: &[f64], cov: &[Vec<f64>], grad_b: &[f64]) -> f64 {
    let mut sum = 0.0;
    for (i, ga) in grad_a.iter().enumerate() {
        for (j, gb) in grad_b.iter().enumerate() {
            sum += ga * cov[i][j] * gb;
        }
    }
    sum
}

fn matrix(v: &Value) -> Vec<Vec<f64>> {
    v.as_array()
        .expect("matrix")
        .iter()
        .map(|row| row.as_array().expect("row").iter().map(num).collect())
        .collect()
}

fn gradient(r: &Value) -> Vec<f64> {
    r["gradient"]
        .as_array()
        .expect("gradient")
        .iter()
        .map(num)
        .collect()
}

#[test]
fn propagation_cases_cover_shared_and_correlated_inputs() {
    let doc = load();
    for name in [
        "product_quotient",
        "input_passed_twice",
        "independent_and_correlated",
        "chained_functions",
        "exact_input",
        "zero_derivative",
        "sqrt_p_shared_with_slip",
        "scale_near_f64_limit",
        "scale_near_f32_limit",
        "product_quotient_f32",
        "steam_water",
    ] {
        let c = case(&doc, name);
        let n = c["inputs"].as_array().unwrap().len();
        let results = c["results"].as_array().unwrap();
        let cov = matrix(&c["result_covariance"]);
        assert_eq!(cov.len(), results.len(), "{name}");
        for (a, row) in cov.iter().enumerate() {
            assert_eq!(row.len(), results.len(), "{name}");
            for (b, v) in row.iter().enumerate() {
                assert_eq!(*v, cov[b][a], "{name} symmetric");
            }
        }
        for r in results {
            assert!(r["value"].is_string(), "{name} value");
            assert_eq!(gradient(r).len(), n, "{name} gradient");
            assert!(r["tolerance"]["abs_scale"].is_string());
        }
        let ic = matrix(&c["input_covariance"]);
        assert_eq!(ic.len(), n);
    }
    let steam = case(&doc, "steam_water");
    assert_eq!(steam["results"].as_array().unwrap().len(), 5);
    let shared = case(&doc, "sqrt_p_shared_with_slip");
    let cov = matrix(&shared["result_covariance"]);
    assert!(cov[0][1] != 0.0, "shared input gives non-zero covariance");
}

#[test]
fn fixture_changes_when_density_correlation_is_removed() {
    let doc = load();
    let c = case(&doc, "steam_water");
    let cov = matrix(&c["input_covariance"]);
    let r = c["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == "homogeneous_density")
        .unwrap();
    let g = gradient(r);
    let with = quad(&g, &cov, &g).sqrt();
    let saved = num(&r["std_dev"]);
    assert!(((with - saved) / saved).abs() < 1e-12, "{with} vs {saved}");
    let mut diag = cov.clone();
    for (i, row) in diag.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            if i != j {
                *v = 0.0;
            }
        }
    }
    let without = quad(&g, &diag, &g).sqrt();
    assert!(
        ((without - saved) / saved).abs() > 1e-6,
        "{without} vs {saved}"
    );
}

#[test]
fn undefined_case_is_not_saved_as_zero() {
    let doc = load();
    let c = case(&doc, "undefined_derivative");
    let r = &c["results"][0];
    assert_eq!(r["undefined"], true);
    assert!(r["gradient"].is_null());
    assert!(r.get("std_dev").is_none());
    assert!(c["result_covariance"].is_null());
}

#[test]
fn propagation_fixture_records_sources_and_input_types() {
    let doc = load();
    let h = &doc["header"];
    assert_eq!(h["generator"], "gen_propagation.py");
    assert_eq!(h["precision"], "50 decimal digits");
    assert_eq!(h["routes"].as_array().unwrap().len(), 2);
    assert!(h["package_versions"]["mpmath"].is_string());
    assert!(
        h["package_versions"]["uncertainties"]
            .as_str()
            .unwrap()
            .contains("not run")
    );
    let types: Vec<&str> = h["input_types"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap())
        .collect();
    assert_eq!(types, ["f32", "f64"]);
    assert!(h["tolerance_rule"].as_str().unwrap().contains("rel_tol"));
    for c in doc["cases"].as_array().unwrap() {
        let t = c["input_type"].as_str().unwrap();
        assert!(t == "f32" || t == "f64");
        if t == "f32" {
            for i in c["inputs"].as_array().unwrap() {
                let x: f64 = i["nominal"].as_str().unwrap().parse().unwrap();
                #[expect(clippy::cast_possible_truncation, reason = "checks f32 rounding")]
                let r = f64::from(x as f32);
                assert_eq!(x, r);
            }
        }
    }
}
