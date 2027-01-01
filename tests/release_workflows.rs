//! Reads the release workflows: every program a job calls is installed earlier in that job,
//! and every `$LIB_` name in use is defined.
//! The crate package has no `.github/` folder; there the tests pass with a message.

use std::fs;
use std::path::Path;

/// Splits a workflow into its jobs: (job name, lines of the job).
fn jobs(text: &str) -> Vec<(String, Vec<&str>)> {
    let mut out: Vec<(String, Vec<&str>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if !line.starts_with(' ') && !line.trim().is_empty() {
            in_jobs = false;
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), Vec::new()));
        } else if let Some(job) = out.last_mut() {
            job.1.push(line);
        }
    }
    out
}

fn calls(line: &str, program: &str) -> bool {
    let t = line.trim_start();
    !t.starts_with('#')
        && !t.starts_with("- name:")
        && line.split_whitespace().any(|w| w == program)
}

/// Names `$LIB_X` or `${LIB_X}` or `-e LIB_X` that are used.
fn used_lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(pos) = text[i..].find("LIB_") {
        let start = i + pos;
        let mut end = start;
        while end < bytes.len()
            && (bytes[end].is_ascii_uppercase()
                || bytes[end] == b'_'
                || bytes[end].is_ascii_digit())
        {
            end += 1;
        }
        let before = text[..start].chars().next_back().unwrap_or(' ');
        let name = text[start..end].to_string();
        let defined_here = text[end..].starts_with(':');
        if !defined_here
            && !names.contains(&name)
            && (before == '$' || before == '{' || before == ' ')
        {
            names.push(name);
        }
        i = end.max(start + 4);
    }
    names
}

/// Returns one message for each fault found in a workflow text.
fn check(file: &str, text: &str) -> Vec<String> {
    let mut faults = Vec::new();
    for name in used_lib_names(text) {
        let key = format!("{name}:");
        if !text.lines().any(|l| l.trim_start().starts_with(&key)) {
            faults.push(format!("{file}: {name} is used and not defined"));
        }
    }
    for (job, lines) in jobs(text) {
        let first = |pred: &dyn Fn(&str) -> bool| lines.iter().position(|l| pred(l));
        let cpanm_call = first(&|l| calls(l, "cpanm"));
        if let Some(call) = cpanm_call {
            let install = first(&|l| l.contains("install -y cpanminus"));
            let perl5lib = first(&|l| l.contains("PERL5LIB=") && l.contains("GITHUB_ENV"));
            if install.is_none_or(|p| p > call) {
                faults.push(format!(
                    "{file}: job {job} calls cpanm before it installs it"
                ));
            }
            if perl5lib.is_none_or(|p| p > call) {
                faults.push(format!(
                    "{file}: job {job} calls cpanm without PERL5LIB in GITHUB_ENV"
                ));
            }
        }
        if let Some(call) = first(&|l| l.contains("-m pytest")) {
            let install = first(&|l| l.contains("pip install") && l.contains("pytest"));
            if install.is_none_or(|p| p > call) {
                faults.push(format!(
                    "{file}: job {job} runs pytest before it installs it"
                ));
            }
        }
        let java_use = first(&|l| ["javac", "java", "mvn"].iter().any(|p| calls(l, p)));
        if let Some(call) = java_use {
            let setup = first(&|l| l.contains("actions/setup-java@"));
            if setup.is_none_or(|p| p > call) {
                faults.push(format!(
                    "{file}: job {job} uses Java without an earlier setup-java step"
                ));
            }
        }
    }
    faults
}

#[test]
fn release_workflows_install_what_they_call() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        eprintln!("release_workflows: .github/workflows is not in this package; test skipped");
        return;
    }
    let mut faults = Vec::new();
    let mut seen = 0;
    for name in [
        "release.yml",
        "npm.yml",
        "wheels.yml",
        "nuget.yml",
        "cpan.yml",
        "maven.yml",
        "c-release.yml",
    ] {
        let path = dir.join(name);
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        seen += 1;
        faults.extend(check(name, &text));
    }
    assert_eq!(seen, 7);
    assert!(faults.is_empty(), "workflow faults:\n{}", faults.join("\n"));
}

#[test]
fn undefined_lib_name_fails_and_is_named() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let faults = check("t.yml", text);
    assert_eq!(
        faults,
        vec!["t.yml: LIB_B is used and not defined".to_string()]
    );
}

#[test]
fn missing_installs_are_found() {
    let text = "jobs:\n  j:\n    steps:\n      - run: cpanm X\n      - run: python -m pytest\n      - run: javac A.java\n";
    assert_eq!(check("t.yml", text).len(), 4);
}

#[test]
fn maven_jar_checks_tags_without_restricting_branch_builds() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github");
    if !dir.is_dir() {
        eprintln!("release_workflows: .github is not in this package; test skipped");
        return;
    }
    let text = fs::read_to_string(dir.join("workflows/maven.yml"))
        .expect("the repository must contain the Maven workflow");
    let jar = jobs(&text)
        .into_iter()
        .find(|(name, _)| name == "jar")
        .expect("Maven must have a jar job")
        .1;
    let check = jar
        .iter()
        .position(|line| line.trim() == "node java/tools/tag-check.mjs")
        .expect("jar must call the dedicated tag check");
    let assemble = jar
        .iter()
        .position(|line| line.contains("nice -n 10 mvn"))
        .expect("jar must assemble the package");
    assert!(check < assemble);
    assert!(!text.contains("\"$GITHUB_EVENT_NAME\" == push"));
    assert!(text.contains("push:\n    tags: ['v*']\n  workflow_dispatch:"));
    assert!(text.contains(
        "publish:\n    needs: replay\n    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"
    ));
}
