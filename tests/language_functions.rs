//! Tests for `tools/check_language_functions.py`: language parity, `--self-test`, `--exports`, and `tools/language_gaps.txt`.

use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

fn script_if_available() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tool = root.join("tools/check_language_functions.py");
    let repository = root.join(".git").exists();
    assert!(
        tool.is_file() || !repository,
        "tools/check_language_functions.py is missing"
    );
    let python = Command::new("python3").arg("--version").output();
    if !tool.is_file() || !python.is_ok_and(|out| out.status.success()) {
        return None;
    }
    Some(tool)
}

fn make_temp_tree(
    label: &str,
    tool: &Path,
    files: &[(&str, &str)],
) -> Result<PathBuf, Box<dyn Error>> {
    let root = std::env::temp_dir().join(format!("rm_lang_fn_{label}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("tools"))?;
    fs::copy(tool, root.join("tools/check_language_functions.py"))?;
    for (rel, content) in files {
        let dest = root.join(rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(dest, content)?;
    }
    Ok(root)
}

fn run_script(script: &Path, args: &[&str]) -> Result<(bool, String), Box<dyn Error>> {
    let out = Command::new("python3")
        .arg("-I")
        .arg(script)
        .args(args)
        .output()?;
    let combined = [out.stdout, out.stderr].concat();
    Ok((
        out.status.success(),
        String::from_utf8_lossy(&combined).into_owned(),
    ))
}

#[test]
fn self_test_and_repo_language_check_pass_and_name_lost_function() -> TestResult {
    let Some(tool) = script_if_available() else {
        return Ok(());
    };
    let (ok_self, out_self) = run_script(&tool, &["--self-test"])?;
    assert!(ok_self, "--self-test failed:\n{out_self}");
    assert!(
        out_self.contains("languages: good,"),
        "unexpected --self-test output:\n{out_self}"
    );

    let (ok_repo, out_repo) = run_script(&tool, &[])?;
    assert!(ok_repo, "repo check failed:\n{out_repo}");
    assert!(
        out_repo.contains("languages: good,"),
        "unexpected repo output:\n{out_repo}"
    );

    // Given a language that loses one function, when the check and --self-test run,
    // then the function and the language are named.
    let header = "int32_t rm_uncertain_add(void);\nint32_t rm_uncertain_sin(void);\nint32_t rm_uncertain_cos(void);\n";
    let root = make_temp_tree(
        "lost",
        &tool,
        &[
            ("capi/include/ricemath_uncertain.h", header),
            ("go/math.go", "package u\nfunc Add() {}\nfunc Sin() {}\n"),
        ],
    )?;
    let temp_script = root.join("tools/check_language_functions.py");
    let (ok_self_small, out_self_small) = run_script(&temp_script, &["--self-test"])?;
    assert!(ok_self_small, "temp --self-test failed:\n{out_self_small}");
    let (ok_lost, out_lost) = run_script(&temp_script, &[])?;
    fs::remove_dir_all(&root)?;
    assert!(!ok_lost, "expected failure when cos is absent");
    assert!(
        out_lost.contains("go: cos is absent"),
        "expected 'go: cos is absent', got:\n{out_lost}"
    );
    Ok(())
}

#[test]
fn gap_list_fails_when_listed_function_is_written_until_removed() -> TestResult {
    let Some(tool) = script_if_available() else {
        return Ok(());
    };
    let header = "int32_t rm_uncertain_add(void);\nint32_t rm_uncertain_sin(void);\nint32_t rm_uncertain_cos(void);\n";
    let root = make_temp_tree(
        "gaps",
        &tool,
        &[
            ("capi/include/ricemath_uncertain.h", header),
            ("go/math.go", "package u\nfunc Add() {}\nfunc Sin() {}\n"),
        ],
    )?;
    let temp_script = root.join("tools/check_language_functions.py");

    // Initial --write records cos: go in tools/language_gaps.txt.
    let (ok_write, out_write) = run_script(&temp_script, &["--write"])?;
    assert!(ok_write, "--write failed:\n{out_write}");
    let gaps_text = fs::read_to_string(root.join("tools/language_gaps.txt"))?;
    assert!(
        gaps_text.contains("cos: go"),
        "expected 'cos: go' in language_gaps.txt, got:\n{gaps_text}"
    );

    // Now write cos in Go while leaving cos: go in tools/language_gaps.txt.
    fs::write(
        root.join("go/math.go"),
        "package u\nfunc Add() {}\nfunc Sin() {}\nfunc Cos() {}\n",
    )?;
    let (ok_stale, out_stale) = run_script(&temp_script, &[])?;
    assert!(
        !ok_stale,
        "expected check to fail when listed gap is written"
    );
    assert!(
        out_stale.contains("go: cos is there: run --write"),
        "expected stale gap error, got:\n{out_stale}"
    );

    // Removing the stale line via --write makes the check pass and shrinks the file.
    let (ok_clean, out_clean) = run_script(&temp_script, &["--write"])?;
    let updated_gaps = fs::read_to_string(root.join("tools/language_gaps.txt"))?;
    fs::remove_dir_all(&root)?;
    assert!(
        ok_clean,
        "expected check to pass after removing gap:\n{out_clean}"
    );
    assert!(
        !updated_gaps.contains("cos"),
        "expected cos to be removed from gaps:\n{updated_gaps}"
    );
    Ok(())
}

#[test]
fn exports_check_matches_header_against_compiled_c_library() -> TestResult {
    let Some(tool) = script_if_available() else {
        return Ok(());
    };
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let shared_lib = repo_root.join("target/release/libricemath_uncertain_capi.so");
    if !shared_lib.is_file() {
        return Ok(());
    }
    let Some(lib_arg) = shared_lib.to_str() else {
        return Ok(());
    };
    let (ok_exports, out_exports) = run_script(&tool, &["--exports", lib_arg])?;
    assert!(ok_exports, "--exports failed:\n{out_exports}");

    // Removing one declaration from a copy of the header must report it as in the library and not in the header.
    let header_text = fs::read_to_string(repo_root.join("capi/include/ricemath_uncertain.h"))?;
    let trimmed_header = header_text
        .lines()
        .filter(|line| !line.contains("rm_uncertain_hypot("))
        .collect::<Vec<_>>()
        .join("\n");
    let root = make_temp_tree(
        "exports",
        &tool,
        &[("capi/include/ricemath_uncertain.h", &trimmed_header)],
    )?;
    let temp_script = root.join("tools/check_language_functions.py");
    let (ok_diff, out_diff) = run_script(&temp_script, &["--exports", lib_arg])?;
    fs::remove_dir_all(&root)?;
    assert!(
        !ok_diff,
        "expected --exports failure when header omits hypot"
    );
    assert!(
        out_diff.contains("rm_uncertain_hypot is in the library and not in the header"),
        "unexpected --exports mismatch message:\n{out_diff}"
    );
    Ok(())
}
