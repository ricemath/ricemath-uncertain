//! The Rust examples of README.md compile when a user copies them.
//!
//! rustdoc hides a line that starts with "# ", but crates.io and GitHub show it,
//! and the copied code then has lines that do not compile.

use std::fs;

#[test]
fn readme_rust_blocks_show_no_hidden_lines() {
    // The crate package may not hold README.md; then there is nothing to check here.
    let Ok(page) = fs::read_to_string("README.md") else {
        return;
    };
    let mut in_rust = false;
    let mut hidden = Vec::new();
    for (index, line) in page.lines().enumerate() {
        let trimmed = line.trim_start();
        if !in_rust {
            if let Some(info) = trimmed.strip_prefix("```") {
                in_rust = info.trim() == "rust";
            }
            continue;
        }
        if trimmed.starts_with("```") {
            in_rust = false;
            continue;
        }
        if line.starts_with("# ") || line == "#" {
            hidden.push(index + 1);
        }
    }
    assert!(
        hidden.is_empty(),
        "README.md rust blocks show hidden lines (a copied example does not compile) at lines: {hidden:?}"
    );
}
