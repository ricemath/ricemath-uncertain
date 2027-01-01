//! Given/When/Then checks for the public-function documentation gate.

use std::io::Write;
use std::process::{Command, Output, Stdio};

mod tool_present;
use tool_present::tool_present;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const SECTIONS: &str = "/// # Usage\n/// # Examples\n/// # See also\n";

fn check_source(source: &str) -> Option<Output> {
    let script = r"
import pathlib, runpy, sys, tempfile
checker = runpy.run_path('tools/lint/check_fn_docs.py')
with tempfile.TemporaryDirectory() as directory:
    root = pathlib.Path(directory)
    (root / 'src' / 'nested').mkdir(parents=True)
    (root / 'src' / 'nested' / 'sample.rs').write_text(sys.stdin.read(), encoding='utf-8')
    checker['main'].__globals__['ROOT'] = root
    sys.exit(checker['main']())
";
    if !tool_present("python3", "--version") {
        return None;
    }
    let child = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(ROOT)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => {
            assert_ne!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref(),
                Ok("1"),
                "MISSING TOOL: python3: {error}"
            );
            eprintln!("SKIP: python3 cannot start: {error}");
            return None;
        }
    };
    child
        .stdin
        .take()
        .expect("checker stdin")
        .write_all(source.as_bytes())
        .expect("write source");
    Some(child.wait_with_output().expect("checker output"))
}

#[test]
fn given_missing_sections_when_checked_then_report_file_line_and_fail() {
    let Some(output) = check_source("// input\npub fn undocumented() {}\n") else {
        return;
    };
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stdout).expect("UTF-8 diagnostic"),
        "src/nested/sample.rs:2: missing Usage, Examples, See also\n"
    );
}

#[test]
fn given_result_when_errors_missing_then_fail_but_documented_result_passes() {
    let declaration = "#[must_use]\npub async unsafe fn fallible(\n)\n -> core::result::Result<(), ()> { Ok(()) }";
    let Some(output) = check_source(&format!("{SECTIONS}{declaration}")) else {
        return;
    };
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("missing Errors"));
    let Some(output) = check_source(&format!("{SECTIONS}/// # Errors\n{declaration}")) else {
        return;
    };
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_templates_and_literals_when_checked_then_only_public_functions_count() {
    let source = format!(
        r##"
// pub fn comment() {{}}
/* pub fn block_comment() {{}} */
const TEXT: &str = r#"pub fn string_literal() {{}}"#;
pub(crate) fn restricted() {{}}
fn private() {{}}
{SECTIONS}
#[doc = concat!("summary", stringify!($name))]
pub fn $name<T>(value: T) -> T {{ value }}
{SECTIONS}
#[cfg(
    feature = "mc"
)]
pub const fn qualified() {{}}
"##
    );
    let Some(output) = check_source(&source) else {
        return;
    };
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_headings_in_example_when_checked_then_they_do_not_satisfy_sections() {
    let Some(output) = check_source(
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn example() {}",
    ) else {
        return;
    };
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn given_crate_when_documentation_lint_runs_then_it_passes() {
    if !tool_present("python3", "--version") {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(ROOT)
        .output();
    let output = match output {
        Ok(output) => output,
        Err(error) => {
            assert_ne!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref(),
                Ok("1"),
                "MISSING TOOL: python3: {error}"
            );
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(output.status.success(), "{output:?}");
}
