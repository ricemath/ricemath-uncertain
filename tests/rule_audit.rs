//! Specifications and number forms stay in sync with public declarations.

use std::path::Path;
use std::process::Command;

fn audit(arguments: &[&str]) -> Option<std::process::Output> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/parts.py").is_file() && !root.join(".git").exists() {
        eprintln!("rule audit: repository tools are absent from this package; check skipped");
        return None;
    }
    assert!(root.join("tools/rule_audit.py").is_file());
    Some(
        Command::new("python3")
            .args(["-I", "tools/rule_audit.py"])
            .args(arguments)
            .current_dir(root)
            .output()
            .expect("repository checks require python3"),
    )
}

#[test]
fn specifications_and_number_forms_match_public_functions() {
    let Some(output) = audit(&["--check"]) else {
        return;
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn audit_detects_missing_stale_and_new_functions() {
    let Some(output) = audit(&["--self-test"]) else {
        return;
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
