//! Repository test: the wheel workflow stages the licence files before each `maturin build`
//! and checks the built wheels before each upload. The source package job calls neither.
//! The check reads .github/workflows/wheels.yml as text (standard library only); a changed
//! copy of the text that drops a call must be refused.

use std::fs;
use std::path::PathBuf;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

fn workflow_text() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/wheels.yml");
    fs::read_to_string(&path).expect("read .github/workflows/wheels.yml")
}

/// The job name of a line such as `  wheels:`, or None.
fn job_name(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("  ")?;
    if rest.starts_with(' ') {
        return None;
    }
    let name = rest.strip_suffix(':')?;
    let plain = !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '-');
    plain.then_some(name)
}

/// The jobs of the workflow, in order: (job name, lines of the job).
fn jobs(text: &str) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if let Some(name) = job_name(line) {
            out.push((name.to_string(), Vec::new()));
        } else if let Some((_, lines)) = out.last_mut() {
            lines.push(line.to_string());
        }
    }
    out
}

fn is_step_start(line: &str) -> bool {
    line.starts_with("      - ")
}

fn is_build(line: &str) -> bool {
    line.contains("maturin build") && !line.trim_start().starts_with('#')
}

/// Every rule the workflow breaks; an empty list means the workflow obeys the rules.
fn problems(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (job, lines) in jobs(text) {
        if job == "sdist" && lines.iter().any(|l| l.contains(STAGE)) {
            found.push(format!(
                "{job}: calls {STAGE}, but the source package job must not"
            ));
        }
        let builds: Vec<usize> = (0..lines.len()).filter(|&i| is_build(&lines[i])).collect();
        for (k, &b) in builds.iter().enumerate() {
            // The staging call must sit in the same step, before the build line.
            let step = (0..=b)
                .rev()
                .find(|&i| is_step_start(&lines[i]))
                .unwrap_or(0);
            if !lines[step..b].iter().any(|l| l.contains(STAGE)) {
                found.push(format!(
                    "{job}: maturin build (job line {}) has no {STAGE} call before it in its step",
                    b + 1
                ));
            }
            // The next check must come before the next build and before the next upload.
            let next_build = builds.get(k + 1).copied().unwrap_or(lines.len());
            let upload = (b + 1..lines.len())
                .find(|&i| lines[i].contains("upload-artifact@"))
                .unwrap_or(lines.len());
            let check = (b + 1..lines.len()).find(|&i| lines[i].contains(CHECK));
            match check {
                Some(c) if c < next_build.min(upload) => {}
                _ => found.push(format!("{job}: maturin build (job line {}) is not followed by {CHECK} before its upload", b + 1)),
            }
        }
    }
    found
}

#[test]
fn workflow_stages_and_checks_every_wheel_build() {
    let text = workflow_text();
    assert!(text.contains(STAGE), "the workflow never calls {STAGE}");
    assert!(
        problems(&text).is_empty(),
        "wheels.yml breaks the licence rules: {:?}",
        problems(&text)
    );
}

#[test]
fn a_step_without_the_staging_call_is_refused() {
    let text = workflow_text();
    let changed = text.replace("bash tools/python/stage_licences.sh", "true");
    assert_ne!(changed, text, "the test must change the copy");
    let found = problems(&changed);
    assert!(
        found.iter().any(|p| p.contains(STAGE)),
        "a copy without the staging call must be refused, got {found:?}"
    );
}

#[test]
fn a_wheel_job_without_the_check_is_refused() {
    let text = workflow_text();
    let changed = text.replace(CHECK, "true");
    assert_ne!(changed, text, "the test must change the copy");
    let found = problems(&changed);
    assert!(
        found.iter().any(|p| p.contains(CHECK)),
        "a copy without the wheel check must be refused, got {found:?}"
    );
}

#[test]
fn a_staging_call_in_the_source_package_job_is_refused() {
    let text = workflow_text();
    let changed = text.replace(
        "tools/python/build_sdist.sh sdist-out",
        "bash tools/python/stage_licences.sh\n          tools/python/build_sdist.sh sdist-out",
    );
    assert_ne!(changed, text, "the test must change the copy");
    let found = problems(&changed);
    assert!(
        found.iter().any(|p| p.starts_with("sdist:")),
        "a staging call in the source package job must be refused, got {found:?}"
    );
}
