//! Checks that `docs/validation/` lists every public function once and repeats the numbers
//! of `docs/validation-report.json` and the fixture line counts.
#![cfg(feature = "alloc")]

use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const GROUPS: [&str; 7] = [
    "arithmetic",
    "exp-log",
    "powers",
    "trigonometric",
    "hyperbolic",
    "special",
    "correlation",
];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{ROOT}/{path}"))
        .unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn page(group: &str) -> String {
    read(&format!("docs/validation/{group}.md"))
}

fn report() -> Value {
    serde_json::from_str(&read("docs/validation-report.json")).expect("report is JSON")
}

fn entries(report: &Value) -> &Vec<Value> {
    report["functions"].as_array().expect("functions array")
}

/// Names in backticks inside the function list (the text before the first `## `).
fn listed(text: &str) -> Vec<String> {
    let head = text.split("\n## ").next().unwrap_or("");
    head.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

fn pub_fns() -> Vec<String> {
    let mut names = Vec::new();
    for file in ["src/uncertain.rs", "src/fixed.rs", "src/mc.rs"] {
        for line in read(file).lines() {
            if let Some(rest) = line.trim().strip_prefix("pub fn ") {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() {
                    names.push(name);
                }
            }
        }
    }
    names
}

fn group_of(function: &str) -> Option<&'static str> {
    GROUPS
        .iter()
        .copied()
        .find(|g| listed(&page(g)).iter().any(|n| n == function))
}

#[test]
fn every_function_has_a_page() {
    let report = report();
    let mut names = pub_fns();
    names.extend(
        entries(&report)
            .iter()
            .map(|e| e["function"].as_str().unwrap().to_string()),
    );
    names.sort();
    names.dedup();
    for name in &names {
        let pages: Vec<&str> = GROUPS
            .iter()
            .copied()
            .filter(|g| listed(&page(g)).contains(name))
            .collect();
        assert_eq!(
            pages.len(),
            1,
            "`{name}` must be in the function list of exactly one page, found {pages:?}"
        );
    }
    let index = read("docs/validation/README.md");
    for group in GROUPS {
        assert!(
            index.contains(&format!("({group}.md)")),
            "docs/validation/README.md does not link {group}.md"
        );
    }
}

#[test]
fn report_lines_match() {
    let report = report();
    for e in entries(&report) {
        let function = e["function"].as_str().unwrap();
        let group = group_of(function).unwrap_or_else(|| panic!("no page lists `{function}`"));
        let max = e["max_rel_error"].as_f64().unwrap();
        let tol = e["tolerance"].as_f64().unwrap();
        let case = e["case"]
            .as_u64()
            .map_or("-".to_string(), |c| c.to_string());
        let line = format!(
            "| {function} | {} | {} | {} | {} | {max:.3e} | {tol:.3e} | {:.3} | {case} |",
            e["route"].as_str().unwrap(),
            e["cases"],
            e["u4_endpoints"],
            e["skipped_components"],
            max / tol,
        );
        assert!(
            page(group).lines().any(|l| l == line),
            "docs/validation/{group}.md lacks the line: {line}"
        );
    }
}

#[test]
fn case_counts_match_the_fixtures() {
    let report = report();
    let mut sums: BTreeMap<(String, String), u64> = BTreeMap::new();
    let mut per_page: BTreeMap<(&str, String, String), u64> = BTreeMap::new();
    for e in entries(&report) {
        let key = (
            e["fixture"].as_str().unwrap().to_string(),
            e["route"].as_str().unwrap().to_string(),
        );
        let cases = e["cases"].as_u64().unwrap();
        *sums.entry(key.clone()).or_default() += cases;
        let group = group_of(e["function"].as_str().unwrap()).expect("listed function");
        *per_page.entry((group, key.0, key.1)).or_default() += cases;
    }
    for ((fixture, route), sum) in &sums {
        let path = format!("tests/fixtures/{fixture}_{route}.jsonl");
        let data_lines = read(&path).lines().count() as u64 - 1;
        assert_eq!(
            *sum, data_lines,
            "{path}: report cases {sum}, data lines {data_lines}"
        );
    }
    for ((group, fixture, route), sum) in &per_page {
        let line = format!("Total cases, fixture {fixture}, route {route}: {sum}");
        assert!(
            page(group).lines().any(|l| l == line),
            "docs/validation/{group}.md lacks the line: {line}"
        );
    }
}

#[test]
fn routes_are_named() {
    let report = report();
    let o = report["routes"]["o"].as_str().unwrap();
    let x = report["routes"]["x"].as_str().unwrap();
    for group in GROUPS {
        let text = page(group);
        let mut needs: Vec<String> = Vec::new();
        if group == "correlation" {
            needs.extend(
                ["tests/core.rs", "tests/replay_fixed.rs", "tests/mc.rs"].map(String::from),
            );
        } else {
            needs.push(format!("route O ({o})"));
            needs.push(format!("route X ({x})"));
            let fixtures: Vec<&str> = entries(&report)
                .iter()
                .filter(|e| group_of(e["function"].as_str().unwrap()) == Some(group))
                .map(|e| e["fixture"].as_str().unwrap())
                .collect();
            for fixture in ["arith", "math"] {
                if fixtures.contains(&fixture) {
                    needs.push(format!("tests/replay_{fixture}.rs"));
                }
            }
        }
        for need in needs {
            assert!(
                text.contains(&need),
                "docs/validation/{group}.md does not name: {need}"
            );
        }
    }
}
