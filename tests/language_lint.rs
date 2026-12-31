//! Given/When/Then coverage for standalone language lint selection and errors.
#![cfg(unix)]

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Repo(PathBuf);

impl Repo {
    fn new() -> Option<Self> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        // Cargo keeps tools/oracle fixtures in the archive, but not repository
        // tooling. Cargo.toml.orig identifies that unpacked package even though
        // its partial tools/ directory exists. A checkout must still have lint.sh.
        if !root.join("tools").is_dir() || root.join("Cargo.toml.orig").is_file() {
            eprintln!("SKIP: repository tooling is absent from the unpacked crate");
            return None;
        }
        let repo = Self(std::env::temp_dir().join(format!(
            "uncertain-language-lint-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )));
        for folder in ["tools", "wasm", "php/src", "bin", "home"] {
            fs::create_dir_all(repo.0.join(folder)).expect("create temporary folder");
        }
        fs::copy(root.join("tools/lint.sh"), repo.0.join("tools/lint.sh"))
            .expect("tools/lint.sh must exist when tools/ exists");
        for tool in [
            "git", "dirname", "mktemp", "rm", "sort", "cut", "grep", "cat", "touch",
        ] {
            let output = Command::new("/bin/sh")
                .args(["-c", "command -v \"$1\"", "sh", tool])
                .output()
                .expect("locate test utility");
            assert!(output.status.success(), "required test utility {tool}");
            let target = String::from_utf8(output.stdout).expect("utility path");
            let system = Path::new("/usr/bin").join(tool);
            let target = if system.exists() {
                system
            } else {
                PathBuf::from(target.trim())
            };
            symlink(target, repo.0.join("bin").join(tool)).expect("link utility");
        }
        repo.git(&["init", "-q"]);
        repo.git(&["config", "user.email", "test@example.invalid"]);
        repo.git(&["config", "user.name", "Lint test"]);
        fs::write(repo.0.join("wasm/base.js"), "// test input\n").expect("write base");
        fs::write(repo.0.join("php/src/base.php"), "<?php\n").expect("write base");
        repo.git(&["add", "."]);
        repo.git(&[
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "Initial input",
        ]);
        repo.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        Some(repo)
    }

    fn command(&self, tool: &str) -> Command {
        let mut command = Command::new(tool);
        command
            .current_dir(&self.0)
            .env_clear()
            .env("HOME", self.0.join("home"))
            .env("PATH", self.0.join("bin"));
        command
    }

    fn git(&self, args: &[&str]) {
        let output = self.command("git").args(args).output().expect("run git");
        assert!(output.status.success(), "git {args:?}: {output:?}");
    }

    fn linter(&self, name: &str, status: u8) {
        let path = self.0.join("bin").join(name);
        fs::write(&path, format!("#!/bin/sh\nexit {status}\n")).expect("write fake linter");
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("executable");
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command("/bin/sh")
            .arg("tools/lint.sh")
            .args(args)
            .output()
            .expect("run lint")
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("clean temporary repository");
    }
}

#[test]
fn given_clean_branch_when_lint_runs_then_no_language_is_named() {
    let Some(repo) = Repo::new() else { return };
    let output = repo.run(&[]);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
}

#[test]
fn given_untracked_language_file_when_lint_runs_then_only_that_language_is_checked() {
    let Some(repo) = Repo::new() else { return };
    repo.linter("php", 0);
    fs::write(repo.0.join("php/src/new.php"), "<?php\n").expect("untracked input");
    let output = repo.run(&[]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "lint: php is done\n"
    );
}

#[test]
fn given_committed_or_worktree_change_when_lint_runs_then_only_changed_language_runs() {
    let Some(repo) = Repo::new() else { return };
    repo.linter("php", 0);
    fs::write(repo.0.join("php/src/base.php"), "<?php // changed\n").expect("modify input");
    for committed in [false, true] {
        if committed {
            repo.git(&["add", "php"]);
            repo.git(&[
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-qm",
                "Language change",
            ]);
        }
        let output = repo.run(&[]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "lint: php is done\n"
        );
    }
}

#[test]
fn given_finding_when_lint_runs_then_exit_one_names_language() {
    let Some(repo) = Repo::new() else { return };
    repo.linter("php", 1);
    let output = repo.run(&["php"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint: php has findings"));
}

#[test]
fn given_missing_tool_when_needed_then_lint_fails() {
    let Some(repo) = Repo::new() else { return };
    let output = repo.run(&["php"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let diagnostic = String::from_utf8_lossy(&output.stdout);
    assert!(diagnostic.contains("lint: php has findings"), "{output:?}");
    assert!(diagnostic.contains("php: not found"), "{output:?}");
}

#[test]
fn given_list_when_requested_then_all_present_languages_are_named_without_lint() {
    let Some(repo) = Repo::new() else { return };
    let output = repo.run(&["--list"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "wasm\nphp\n");
}

#[test]
fn given_excel_suppressions_when_gate_check_runs_then_python_validates_the_reason() {
    let Some(repo) = Repo::new() else { return };
    let gate = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh"))
        .expect("read gate in checkout");
    let (_, tail) = gate
        .split_once("python3 -I - <<'EXCEL_LINT'\n")
        .expect("Excel suppression check opener");
    let (script, _) = tail.split_once("\nEXCEL_LINT\n").expect("check terminator");
    fs::create_dir(repo.0.join("excel")).expect("create Excel folder");
    for (source, valid) in [
        (
            "// eslint-disable-next-line no-console -- diagnostic output\n",
            true,
        ),
        ("// eslint-disable-next-line no-console\n", false),
    ] {
        fs::write(repo.0.join("excel/input.ts"), source).expect("write suppression input");
        let mut child = Command::new("python3")
            .args(["-I", "-"])
            .current_dir(&repo.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("run gate suppression check");
        child
            .stdin
            .take()
            .expect("Python input")
            .write_all(script.as_bytes())
            .expect("write Python check");
        let output = child.wait_with_output().expect("finish Python check");
        assert_eq!(output.status.success(), valid, "{output:?}");
        if !valid {
            assert!(
                String::from_utf8_lossy(&output.stderr)
                    .contains("needs a named rule and -- reason")
            );
        }
    }
}
