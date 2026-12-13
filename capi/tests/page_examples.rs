//! Run each C example of `docs/c-api.md` and compare its output with the block after it.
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

type Outcome<T> = Result<T, String>;

/// Find the static library that cargo built for this profile.
fn library(root: &Path) -> Outcome<PathBuf> {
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
        .ok_or_else(|| "static library not found: build ricemath-uncertain-capi".to_owned())
}

fn run_program(root: &Path, source: &str, index: usize) -> Outcome<String> {
    let dir = std::env::temp_dir().join(format!("rm-page-{}-{index}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let (c_file, exe) = (dir.join("p.c"), dir.join("p"));
    std::fs::write(&c_file, source).map_err(|e| e.to_string())?;
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("capi/include"))
        .arg(&c_file)
        .arg(library(root)?)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .map_err(|e| e.to_string())?;
    if !build.status.success() {
        return Err(format!(
            "example {index} does not compile:\n{}\n{source}",
            String::from_utf8_lossy(&build.stderr)
        ));
    }
    let run = Command::new(&exe).output().map_err(|e| e.to_string())?;
    if !run.status.success() {
        return Err(format!("example {index} failed"));
    }
    let _ = std::fs::remove_dir_all(&dir);
    Ok(String::from_utf8_lossy(&run.stdout).into_owned())
}

#[test]
fn every_example_of_the_c_page_prints_the_text_after_it() -> Outcome<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let page = std::fs::read_to_string(root.join("docs/c-api.md")).map_err(|e| e.to_string())?;
    let all = blocks(&page);
    let setup = all
        .iter()
        .find(|(lang, body)| lang == "c" && body.contains(MARK))
        .ok_or("example setup block missing")?;
    let (head, tail) = setup.1.split_once(MARK).ok_or("mark missing")?;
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
        let printed = run_program(&root, &program, index)?;
        if &printed != shown {
            return Err(format!(
                "block {index}: printed {printed:?}, page shows {shown:?}"
            ));
        }
        checked += 1;
    }
    if checked < 50 {
        return Err(format!("only {checked} examples checked"));
    }
    Ok(())
}
