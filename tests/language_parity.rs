//! Regression tests for independent, shrinking per-language gap files.

use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;
const HEADER: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn tree(label: &str) -> Result<Option<Tree>, Box<dyn Error>> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    if !source.is_file() {
        assert!(!Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists());
        return Ok(None);
    }
    if !Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success())
    {
        return Ok(None);
    }
    let tree = Tree(std::env::temp_dir().join(format!("rm_parity_{label}_{}", std::process::id())));
    fs::create_dir_all(tree.0.join("tools"))?;
    fs::copy(source, tree.0.join("tools/check_language_functions.py"))?;
    fs::create_dir_all(tree.0.join("capi/include"))?;
    fs::write(
        tree.0.join("capi/include/ricemath_uncertain.h"),
        "int32_t rm_uncertain_add(void);\nint32_t rm_uncertain_sin(void);\nint32_t rm_uncertain_cos(void);\n",
    )?;
    for (language, file) in [("go", "math.go"), ("java", "Math.java")] {
        fs::create_dir_all(tree.0.join(language))?;
        fs::write(tree.0.join(language).join(file), "Add Sin\n")?;
    }
    Ok(Some(tree))
}

fn check(root: &Path, args: &[&str], success: bool) -> Result<String, Box<dyn Error>> {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_language_functions.py"))
        .args(args)
        .output()?;
    let text = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned();
    assert_eq!(out.status.success(), success, "{text}");
    Ok(text)
}

#[test]
fn language_files_only_shrink_and_other_languages_keep_their_bytes() -> TestResult {
    let Some(tree) = tree("shrink")? else {
        return Ok(());
    };
    let root = &tree.0;
    // Given two languages missing cos, when initialized, then each gets its own sorted file.
    fs::write(root.join("go/math.go"), "Add\n")?;
    check(root, &["--write"], true)?;
    let go = root.join("tools/language_gaps/go.txt");
    let java = root.join("tools/language_gaps/java.txt");
    assert_eq!(fs::read_to_string(&go)?, format!("{HEADER}cos\nsin\n"));
    assert_eq!(fs::read_to_string(&java)?, format!("{HEADER}cos\n"));
    let original = fs::read(&java)?;
    let modified = fs::metadata(&java)?.modified()?;

    // Given Go finishes cos then sin, when checked and written, then its list shrinks and disappears.
    fs::write(root.join("go/math.go"), "Add Cos\n")?;
    assert!(check(root, &[], false)?.contains("go: cos is there: run --write"));
    check(root, &["--write"], true)?;
    assert_eq!(fs::read_to_string(&go)?, format!("{HEADER}sin\n"));
    fs::write(root.join("go/math.go"), "Add Sin Cos\n")?;
    check(root, &["--write"], true)?;
    assert!(!go.exists());
    assert_eq!(fs::read(&java)?, original);
    assert_eq!(fs::metadata(&java)?.modified()?, modified);

    // Given a regression and a new C function, when written, then neither gap is added.
    fs::write(root.join("go/math.go"), "Add\n")?;
    fs::write(root.join("java/Math.java"), "Add\n")?;
    fs::write(
        root.join("capi/include/extra.h"),
        "int32_t rm_uncertain_tan(void);\n",
    )?;
    let errors = check(root, &["--write"], false)?;
    for error in [
        "go: sin is absent",
        "go: cos is absent",
        "java: sin is absent",
        "java: tan is absent",
    ] {
        assert!(errors.contains(error), "{errors}");
    }
    assert!(!go.exists());
    assert_eq!(fs::read(&java)?, original);
    assert_eq!(fs::metadata(&java)?.modified()?, modified);
    Ok(())
}

#[test]
fn wrong_names_and_legacy_gap_file_are_errors_even_with_write() -> TestResult {
    let Some(tree) = tree("invalid")? else {
        return Ok(());
    };
    let root = &tree.0;
    check(root, &["--write"], true)?;
    for filename in ["unknown.txt", "go.md"] {
        let path = root.join("tools/language_gaps").join(filename);
        fs::write(&path, "cos\n")?;
        for args in [&[][..], &["--write"][..]] {
            assert!(check(root, args, false)?.contains("unknown language gap file"));
        }
        fs::remove_file(path)?;
    }
    fs::write(root.join("tools/language_gaps.txt"), "cos: go java\n")?;
    for args in [&[][..], &["--write"][..]] {
        let error = check(root, args, false)?;
        assert!(error.contains("git rm tools/language_gaps.txt"));
        assert!(error.contains("python3 -I tools/check_language_functions.py --write"));
    }
    Ok(())
}

fn git(root: &Path, args: &[&str]) -> Result<String, Box<dyn Error>> {
    let output = Command::new("git")
        .args([
            "-c",
            "user.name=Parity Test",
            "-c",
            "user.email=parity@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()?;
    let text = String::from_utf8_lossy(&[output.stdout, output.stderr].concat()).into_owned();
    assert!(output.status.success(), "git {args:?}: {text}");
    Ok(text.trim().to_owned())
}

#[test]
fn same_function_finished_in_two_languages_merges_without_conflict() -> TestResult {
    if !Command::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success())
    {
        return Ok(());
    }
    let Some(tree) = tree("merge")? else {
        return Ok(());
    };
    let root = &tree.0;
    // Given both languages lack cos, when each completes it independently, then Git merges cleanly.
    check(root, &["--write"], true)?;
    git(root, &["init", "--quiet"])?;
    git(root, &["add", "."])?;
    git(root, &["commit", "--quiet", "-m", "Initial coverage"])?;
    let base = git(root, &["rev-parse", "HEAD"])?;
    fs::write(root.join("go/math.go"), "Add Sin Cos\n")?;
    check(root, &["--write"], true)?;
    git(root, &["add", "."])?;
    git(root, &["commit", "--quiet", "-m", "Complete Go cos"])?;
    let go = git(root, &["rev-parse", "HEAD"])?;
    git(root, &["checkout", "--quiet", "--detach", &base])?;
    fs::write(root.join("java/Math.java"), "Add Sin Cos\n")?;
    check(root, &["--write"], true)?;
    git(root, &["add", "."])?;
    git(root, &["commit", "--quiet", "-m", "Complete Java cos"])?;
    git(root, &["merge", "--quiet", "--no-edit", &go])?;
    assert!(!root.join("tools/language_gaps/go.txt").exists());
    assert!(!root.join("tools/language_gaps/java.txt").exists());
    check(root, &[], true)?;
    Ok(())
}
