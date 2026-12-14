//! Each example of docs/c-api.md is compiled, run, and compared with the block after it.
#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "a test may panic on a bad page"
)]
use core::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Block {
    program: bool,
    code: String,
    expected: String,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn blocks(page: &str) -> Vec<Block> {
    let lines: Vec<&str> = page.lines().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let program = lines[i] == "<!-- program -->";
        if program || lines[i] == "<!-- example -->" {
            assert_eq!(lines[i + 1], "```c", "line {}", i + 1);
            let end = (i + 2..lines.len())
                .find(|&j| lines[j] == "```")
                .expect("end of c block");
            let code = lines[i + 2..end].join("\n");
            let start = (end..lines.len())
                .find(|&j| lines[j] == "```text")
                .expect("text block");
            let stop = (start + 1..lines.len())
                .find(|&j| lines[j] == "```")
                .expect("end of text");
            found.push(Block {
                program,
                code,
                expected: lines[start + 1..stop].join("\n"),
            });
            i = stop;
        }
        i += 1;
    }
    found
}

fn library() -> PathBuf {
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
            .expect("cargo");
        assert!(status.success());
    }
    lib
}

fn compile_and_run(dir: &Path, name: &str, source: &str) -> String {
    let c = dir.join(format!("{name}.c"));
    let exe = dir.join(name);
    fs::write(&c, source).expect("write source");
    let built = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(&c)
        .arg(library())
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .expect("cc");
    assert!(
        built.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&built.stderr)
    );
    let run = Command::new(&exe).output().expect("run");
    assert!(run.status.success(), "{name} failed");
    String::from_utf8(run.stdout)
        .expect("utf8")
        .trim_end_matches('\n')
        .to_string()
}

#[test]
fn page_examples_print_what_the_page_shows() {
    let page = fs::read_to_string(root().join("docs/c-api.md")).expect("page");
    let all = blocks(&page);
    let dir = std::env::temp_dir().join(format!("capi-page-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("dir");
    let mut source = String::from("#include <stdio.h>\n#include \"ricemath_uncertain.h\"\n");
    let mut main = String::from("int main(void) {\n");
    let mut snippets = Vec::new();
    for (n, b) in all.iter().enumerate() {
        if b.program {
            let out = compile_and_run(&dir, &format!("prog{n}"), &format!("{}\n", b.code));
            assert_eq!(out, b.expected, "program {n}");
        } else {
            write!(source, "static void ex{n}(void) {{\n{}\n}}\n", b.code).expect("write");
            writeln!(main, "puts(\"=== {n}\"); ex{n}();\n").expect("write");
            snippets.push(n);
        }
    }
    main += "return 0;\n}\n";
    assert!(snippets.len() >= 40, "snippets: {}", snippets.len());
    let out = compile_and_run(&dir, "examples", &(source + &main));
    let mut got = std::collections::BTreeMap::new();
    let mut current = None;
    for line in out.lines() {
        if let Some(n) = line.strip_prefix("=== ") {
            current = Some(n.parse::<usize>().expect("number"));
            got.insert(current.expect("set"), Vec::new());
        } else {
            got.get_mut(&current.expect("marker first"))
                .expect("entry")
                .push(line);
        }
    }
    for n in snippets {
        assert_eq!(got[&n].join("\n"), all[n].expected, "example {n}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn page_has_a_section_for_each_header_function() {
    let page = fs::read_to_string(root().join("docs/c-api.md")).expect("page");
    let header =
        fs::read_to_string(root().join("capi/include/ricemath_uncertain.h")).expect("header");
    for part in header.split("rm_uncertain_").skip(1) {
        let name: String = part
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if part[name.len()..].starts_with('(') && !name.is_empty() {
            assert!(
                page.contains(&format!("### `rm_uncertain_{name}`")),
                "no section for {name}"
            );
        }
    }
}
