//! Run each C example of `docs/c-api.md` and compare its output with the block after it.
#![expect(
    clippy::panic,
    clippy::map_unwrap_or,
    reason = "test code: a failed step stops the test"
)]
use std::path::{Path, PathBuf};
use std::process::Command;

const MARK: &str = "/* the example goes here */\n";

/// Return the fenced blocks of the page as (language, body) pairs, in order.
fn blocks(page: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut current: Option<(String, String)> = None;
    for line in page.lines() {
        if let Some((_, body)) = current.as_mut() {
            if line == "```" {
                found.extend(current.take());
            } else {
                body.push_str(line);
                body.push('\n');
            }
        } else if let Some(lang) = line.strip_prefix("```") {
            current = Some((lang.to_owned(), String::new()));
        }
    }
    found
}

/// Find the static library that cargo built for this profile.
fn library(root: &Path) -> PathBuf {
    let name = "libricemath_uncertain_capi.a";
    let exe = std::env::current_exe().unwrap_or_default();
    let beside = exe
        .parent()
        .and_then(Path::parent)
        .map(|dir| dir.join(name));
    [beside, Some(root.join("target/release").join(name))]
        .into_iter()
        .flatten()
        .find(|path| path.is_file())
        .unwrap_or_else(|| panic!("static library not found: build ricemath-uncertain-capi"))
}

fn run_program(root: &Path, source: &str, index: usize) -> String {
    let dir = std::env::temp_dir().join(format!("rm-page-{}-{index}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let (c_file, exe) = (dir.join("p.c"), dir.join("p"));
    std::fs::write(&c_file, source).unwrap_or_else(|e| panic!("write: {e}"));
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("capi/include"))
        .arg(&c_file)
        .arg(library(root))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .unwrap_or_else(|e| panic!("cc: {e}"));
    assert!(
        build.status.success(),
        "example {index} does not compile:\n{}\n{source}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&exe)
        .output()
        .unwrap_or_else(|e| panic!("run: {e}"));
    assert!(run.status.success(), "example {index} failed");
    let _ = std::fs::remove_dir_all(&dir);
    String::from_utf8_lossy(&run.stdout).into_owned()
}

#[test]
fn every_example_of_the_c_page_prints_the_text_after_it() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let page =
        std::fs::read_to_string(root.join("docs/c-api.md")).unwrap_or_else(|e| panic!("page: {e}"));
    let all = blocks(&page);
    let setup = all
        .iter()
        .find(|(lang, body)| lang == "c" && body.contains(MARK))
        .map(|(_, body)| body.clone())
        .unwrap_or_else(|| panic!("example setup block missing"));
    let (head, tail) = setup.split_once(MARK).unwrap_or_default();
    let mut checked = 0;
    for (index, pair) in all.windows(2).enumerate() {
        let [(lang, code), (next, shown)] = pair else {
            continue;
        };
        if lang != "c" || next != "text" || code.contains(MARK) {
            continue;
        }
        let program = if code.contains("int main") {
            code.clone()
        } else {
            format!("{head}{code}{tail}")
        };
        assert_eq!(&run_program(&root, &program, index), shown, "block {index}");
        checked += 1;
    }
    assert!(checked >= 50, "only {checked} examples checked");
}
