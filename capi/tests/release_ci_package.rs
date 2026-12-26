//! Given release-ci.yml, when its jobs are read, then each job tests the unpacked package.
#![cfg(test)]

use std::fs;

fn workflow() -> String {
    let path = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(path).expect("release-ci.yml is readable")
}

/// Text of one job: from its `  name:` line to the next job at the same indent.
fn job(text: &str, name: &str) -> String {
    let head = format!("  {name}:");
    let mut lines = text.lines().skip_while(|l| *l != head);
    assert!(lines.next().is_some(), "job {name} missing");
    let body: Vec<&str> = lines
        .take_while(|l| !(l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':')))
        .collect();
    body.join("\n")
}

#[test]
fn each_job_unpacks_and_tests_the_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no cargo package step"
        );
        assert!(
            body.contains("tar -xzf"),
            "{name}: the package is not unpacked"
        );
        assert!(body.contains("unpacked"), "{name}: no unpacked folder");
        assert!(
            body.contains("\"$LIB_CRATE\"-"),
            "{name}: the crate name is not LIB_CRATE"
        );
    }
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}: no check for one .crate file"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    let body = job(&workflow(), "native");
    assert!(body.contains("\"$RUNNER_OS\" = Windows"));
    assert!(body.contains("cygpath -u"));
}

#[test]
fn emulated_job_uses_cross_with_its_config() {
    let body = job(&workflow(), "emulated");
    assert!(body.contains("CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\""));
    assert!(body.contains("cross test --release --target ${{ matrix.target }}"));
}
