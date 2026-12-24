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
fn matrix_has_ten_entries_with_levels_and_flags() {
    let wf = read(".github/workflows/c-release.yml");
    let matrix = wf.split("        include:\n").nth(1).unwrap_or("");
    let matrix = matrix.split("    runs-on:").next().unwrap_or("");
    let entries: Vec<&str> = matrix.split("          - target: ").skip(1).collect();
    assert_eq!(entries.len(), 10);
    let count = |level: &str| {
        entries
            .iter()
            .filter(|e| e.contains(&format!("level: {level}\n")))
            .count()
    };
    assert_eq!(count("baseline"), 6);
    assert_eq!(count("x86-64-v3"), 2);
    assert_eq!(count("x86-64-v4"), 2);
    assert!(
        entries
            .iter()
            .any(|e| e.starts_with("aarch64-pc-windows-msvc") && e.contains("os: windows-11-arm"))
    );
    assert!(wf.contains("-C target-cpu={0} -C target-feature=-fma"));
    assert!(!wf.contains("target-cpu=native"));
    assert!(wf.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(!wf.contains("-eq 5"));
    assert!(wf.contains("-arch=$arch -host_arch=$arch"));
    assert!(wf.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(wf.contains("built and not run"));
    assert!(wf.contains("RICEMATH_UNCERTAIN_LIB"));
    assert!(wf.contains("name: c-archive-${{ matrix.target }}-${{ matrix.level }}"));
}

#[test]
fn docs_list_archives_normal_first() {
    let d = read("docs/c-api.md");
    let normal = d.find("| `ricemath-uncertain-capi-<version>-x86_64-unknown-linux-gnu` |");
    let level = d.find("x86_64-unknown-linux-gnu-x86-64-v3` |");
    assert!(normal.is_some() && level.is_some() && normal < level);
    assert!(d.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(d.contains("aarch64-pc-windows-msvc"));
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
