//! Checks the C release workflow file and the matching docs text.
use std::fs;

fn read(path: &str) -> String {
    // An unreadable file gives empty text, and the checks then fail.
    fs::read_to_string(format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), path)).unwrap_or_default()
}

/// Returns the problems found in a workflow text. Empty means good.
fn problems(wf: &str) -> Vec<String> {
    let mut p = Vec::new();
    for need in ["'v*'", "'c-v*'", "workflow_dispatch:", "SHA256SUMS.txt"] {
        if !wf.contains(need) {
            p.push(format!("missing {need}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !wf.contains(t) {
            p.push(format!("missing target {t}"));
        }
    }
    for line in wf.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        if sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
            p.push(format!("unpinned: {line}"));
        }
    }
    let release = wf.split("\n  release:").nth(1).unwrap_or("");
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .unwrap_or("");
    if !cond.contains("github.event_name == 'push'") {
        p.push("release job not gated on push".into());
    }
    p
}

#[test]
fn workflow_is_good() {
    assert_eq!(
        problems(&read(".github/workflows/c-release.yml")),
        Vec::<String>::new()
    );
}

#[test]
fn check_fails_when_release_ungated() {
    let wf = read(".github/workflows/c-release.yml").replace("github.event_name == 'push' && ", "");
    assert_eq!(problems(&wf), ["release job not gated on push"]);
}

#[test]
fn check_fails_when_pin_removed() {
    let wf = read(".github/workflows/c-release.yml").replacen(
        "@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "@v7",
        1,
    );
    assert!(problems(&wf).iter().any(|m| m.starts_with("unpinned")));
}

#[test]
fn docs_have_prebuilt_section() {
    let d = read("docs/c-api.md");
    for s in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-uncertain/releases",
        "ricemath-uncertain-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(d.contains(s), "missing {s}");
    }
}
