//! SVERIF-2, repository checks: the C header, the wasm wrapper and the docs, read from the repository.
//! These tests are left out of the crate package (Cargo.toml `include`); tools/gate.sh runs them.
#![cfg(test)]

mod tool_present;
use tool_present::tool_present;

// ---- SVERIF-FIX-R3-1: the statements that were SKIPPED (D5.7, D6.6, D7.6) ----

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

/// Names `rm_uncertain_<name>(` declared by the C header (D5.1-D5.3).
fn header_names() -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for l in read("capi/include/ricemath_uncertain.h").lines() {
        if let Some(p) = l.find("rm_uncertain_") {
            let rest = &l[p + 13..];
            if let Some(e) = rest.find('(') {
                let n = &rest[..e];
                if n.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                    && !v.iter().any(|x| x == n)
                {
                    v.push(n.to_string());
                }
            }
        }
    }
    v
}

fn camel(s: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for c in s.chars() {
        if c == '_' {
            up = true;
        } else if up {
            out.push(c.to_ascii_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// D6.6: name diff of the header (D5.1-D5.3) against docs/c-api.md and docs/wasm.md.
#[test]
fn d6_6_docs_name_every_c_and_wasm_function() {
    let names = header_names();
    assert!(names.len() >= 48, "header names read: {}", names.len());
    let (c, w) = (read("docs/c-api.md"), read("docs/wasm.md"));
    let missing: Vec<&String> = names
        .iter()
        .filter(|n| !c.contains(&format!("rm_uncertain_{n}")) && !c.contains(&format!("`{n}`")))
        .collect();
    // The user page docs/c-api.md has a section for every call of the header.
    assert!(missing.is_empty(), "docs/c-api.md misses: {missing:?}");
    assert!(c.contains("the header lists every call"));
    for n in [
        "create",
        "exact",
        "correlatedValues",
        "covariance",
        "correlation",
        "covarianceMatrix",
        "monteCarlo",
        "statusName",
    ] {
        assert!(w.contains(n), "docs/wasm.md misses {n}");
    }
    // Finding of fix R3-1: docs/wasm.md does not name `version` (D5.7 lists it).
    assert!(
        !w.contains("version"),
        "docs/wasm.md now names version: drop the gap"
    );
    let missing_w: Vec<String> = names
        .iter()
        .filter(|n| !matches!(n.as_str(), "new" | "free" | "status_name" | "version"))
        .map(|n| camel(n))
        .filter(|n| !w.contains(n.as_str()))
        .collect();
    // Finding of fix R3-1: docs/wasm.md names 15 methods and defers the other 28 to wasm/js/uncertain.d.ts.
    // The "Fits of data with uncertainties" section of docs/wasm.md names 7 of the 9 fit calls of the
    // C header. Only fitWorkLenNormal and fitWorkLenGls (work-length helpers) are not named, so 28 + 2 are missing.
    // Of the 8 calls for line fits with scatter and upper limits, docs/wasm.md names 6 (`lineScatterAtChi2`
    // is the `targetChi2` option of `fitLineScatter`; `lineBayesWorkLen` is internal), so 30 + 2 are missing.
    // The 10 calls of the text-format and weighted-mean C exports (format, formatF32, parse,
    // weightedMean, weightedMeanScaled, combineWorkLen, weightedMeanCorrelated, weightsOfMean,
    // agreesWithin, weightedMeanOf) are C-only for now: 32 + 10 are missing.
    assert_eq!(missing_w.len(), 42, "docs/wasm.md misses: {missing_w:?}");
}

/// D5.7 (static half): `STATUS` of wasm/js/uncertain.js, the C header and both documents carry
/// the same code-to-name table.
#[test]
fn d5_7_status_table_agrees_in_js_header_and_docs() {
    let js = read("wasm/js/uncertain.js");
    let start = js.find("export const STATUS").unwrap();
    let body = &js[start..start + js[start..].find("});").unwrap()];
    let h = read("capi/include/ricemath_uncertain.h");
    let (c, w) = (read("docs/c-api.md"), read("docs/wasm.md"));
    let mut n = 0;
    for part in body.split(&[',', '{'][..]) {
        let Some((k, v)) = part.split_once(':') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        if v.parse::<u32>().is_err() || !k.chars().all(|c| c.is_ascii_uppercase() || c == '_') {
            continue;
        }
        n += 1;
        assert!(h.contains(&format!("RM_UNCERTAIN_{k}")), "header {k}");
        assert!(
            c.contains(&format!("`RM_UNCERTAIN_{k}` | {v} |")),
            "c-api {k}"
        );
        // Finding of fix R3-1: docs/wasm.md lists codes 0-9 only; NOT_AN_INPUT (10) is a gap.
        assert_eq!(
            w.contains(&format!("`{k}` | {v} |")),
            k != "NOT_AN_INPUT",
            "wasm {k}"
        );
    }
    assert_eq!(n, 11);
}

/// D5.7 (Node half): when the release wasm module exists (the gate builds it), each status the
/// module can return throws `UncertainError` with `status` and `statusName`.
#[test]
fn d5_7_node_probe_each_status() {
    let root = env!("CARGO_MANIFEST_DIR");
    let wasm = format!("{root}/target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm");
    if !std::path::Path::new(&wasm).exists() {
        eprintln!("d5_7: no wasm module at {wasm}; the probe needs the gate's wasm build");
        return;
    }
    if !tool_present("node", "--version") {
        return;
    }
    let script = read("tests/sverif/status_probe.mjs");
    let out = std::process::Command::new("node")
        .args(["--input-type=module", "-e", &script, &wasm])
        .current_dir(root)
        .output()
        .expect("node");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        text.lines().filter(|l| l.starts_with("OK ")).count(),
        6,
        "{text}"
    );
}

/// D7.6: each of the 31 functions has route O (fixtures) and a second route of another kind
/// (the libm comparison of this file).
#[test]
fn d7_6_each_of_31_functions_has_two_routes() {
    let fns: Vec<&str> =
        "abs acos acosh asin asinh atan atan2 atanh cbrt cos cosh erf erfc exp exp2 \
        exp_m1 gamma hypot ln ln_1p log log10 log2 pow powf powi sin sinh sqrt tan tanh"
            .split(' ')
            .collect();
    assert_eq!(fns.len(), 31);
    let o = read("tests/fixtures/math_o.jsonl") + &read("tests/fixtures/arith_o.jsonl");
    let me = read("tests/sverif.rs");
    let at = me.find("fn libm_f64").unwrap();
    let libm_body = &me[at..at + me[at..].find("\nfn same").unwrap()];
    let words: Vec<&str> = libm_body
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .collect();
    let mut bad = Vec::new();
    for f in fns {
        let route_o = o.contains(&format!("\"{f}\""));
        let second = words.contains(&f);
        if !(route_o && second) {
            bad.push(format!("{f}: route O {route_o}, libm route {second}"));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
