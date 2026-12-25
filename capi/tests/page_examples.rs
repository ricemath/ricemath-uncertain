//! Each example of docs/c-api.md is compiled, run, and compared with the block after it.
//! The test links C programs with the library and runs them: Unix only, not musl.
#![cfg(all(unix, not(target_env = "musl")))]
use core::fmt::Write as _;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

type Res<T> = Result<T, String>;

struct Block {
    program: bool,
    code: String,
    expected: String,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn find(lines: &[&str], from: usize, wanted: &str) -> Res<usize> {
    lines
        .iter()
        .enumerate()
        .skip(from)
        .find(|(_, l)| **l == wanted)
        .map(|(j, _)| j)
        .ok_or_else(|| format!("no line {wanted} after line {from}"))
}

fn blocks(page: &str) -> Res<Vec<Block>> {
    let lines: Vec<&str> = page.lines().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let marker = lines.get(i).copied().unwrap_or_default();
        if marker == "<!-- program -->" || marker == "<!-- example -->" {
            let open = find(&lines, i + 1, "```c")?;
            let end = find(&lines, open + 1, "```")?;
            let start = find(&lines, end, "```text")?;
            let stop = find(&lines, start + 1, "```")?;
            found.push(Block {
                program: marker == "<!-- program -->",
                code: lines.get(open + 1..end).unwrap_or_default().join("\n"),
                expected: lines.get(start + 1..stop).unwrap_or_default().join("\n"),
            });
            i = stop;
        }
        i += 1;
    }
    Ok(found)
}

fn library() -> Res<PathBuf> {
    let lib = root().join("target/release/libricemath_uncertain_capi.a");
    if !lib.exists() {
        let status = Command::new("cargo")
            .args([
                "build",
                "--offline",
                "--release",
                "-p",
                "ricemath-uncertain-capi",
            ])
            .current_dir(root())
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("cargo build failed".into());
        }
    }
    Ok(lib)
}

fn compile_and_run(dir: &Path, name: &str, source: &str) -> Res<String> {
    let c = dir.join(format!("{name}.c"));
    let exe = dir.join(name);
    fs::write(&c, source).map_err(|e| e.to_string())?;
    let built = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(&c)
        .arg(library()?)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .map_err(|e| e.to_string())?;
    if !built.status.success() {
        return Err(format!(
            "{name}: {}",
            String::from_utf8_lossy(&built.stderr)
        ));
    }
    let run = Command::new(&exe).output().map_err(|e| e.to_string())?;
    if !run.status.success() {
        return Err(format!("{name} failed"));
    }
    let text = String::from_utf8(run.stdout).map_err(|e| e.to_string())?;
    Ok(text.trim_end_matches('\n').to_string())
}

#[test]
fn page_examples_print_what_the_page_shows() -> Res<()> {
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let page = fs::read_to_string(root().join("docs/c-api.md")).map_err(|e| e.to_string())?;
    let all = blocks(&page)?;
    let dir = std::env::temp_dir().join(format!("capi-page-{}", std::process::id()));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut source = String::from("#include <stdio.h>\n#include \"ricemath_uncertain.h\"\n");
    let mut main = String::from("int main(void) {\n");
    let mut snippets = Vec::new();
    for (n, b) in all.iter().enumerate() {
        if b.program {
            let out = compile_and_run(&dir, &format!("prog{n}"), &format!("{}\n", b.code))?;
            assert_eq!(out, b.expected, "program {n}");
        } else {
            write!(source, "static void ex{n}(void) {{\n{}\n}}\n", b.code)
                .map_err(|e| e.to_string())?;
            writeln!(main, "puts(\"=== {n}\"); ex{n}();").map_err(|e| e.to_string())?;
            snippets.push((n, b));
        }
    }
    main += "return 0;\n}\n";
    assert!(snippets.len() >= 40, "snippets: {}", snippets.len());
    let out = compile_and_run(&dir, "examples", &(source + &main))?;
    let mut got: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
    let mut current = None;
    for line in out.lines() {
        if let Some(n) = line.strip_prefix("=== ") {
            let n = n.parse::<usize>().map_err(|e| e.to_string())?;
            got.insert(n, Vec::new());
            current = Some(n);
        } else if let Some(lines) = current.and_then(|n| got.get_mut(&n)) {
            lines.push(line);
        }
    }
    for (n, b) in snippets {
        let shown = got.get(&n).map(|l| l.join("\n"));
        assert_eq!(shown.as_deref(), Some(b.expected.as_str()), "example {n}");
    }
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn page_has_a_section_for_each_header_function() -> Res<()> {
    let page = fs::read_to_string(root().join("docs/c-api.md")).map_err(|e| e.to_string())?;
    let header = fs::read_to_string(root().join("capi/include/ricemath_uncertain.h"))
        .map_err(|e| e.to_string())?;
    let mut count = 0;
    for part in header.split("rm_uncertain_").skip(1) {
        let name: String = part
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if part
            .get(name.len()..)
            .is_some_and(|rest| rest.starts_with('('))
        {
            count += 1;
            assert!(
                page.contains(&format!("### `rm_uncertain_{name}`")),
                "no section for {name}"
            );
        }
    }
    assert!(count >= 45, "functions read: {count}");
    Ok(())
}
