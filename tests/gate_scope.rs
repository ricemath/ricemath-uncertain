//! Runs the self-test of `tools/gate_scope.py`, which checks the review gate rules.

use std::path::Path;
use std::process::Command;

/// The self-test passes when the script is present and python3 is installed.
/// The crate package has no tools/ folder, so the test passes with a message there.
#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("gate_scope: tools/gate_scope.py is not in this package; test skipped");
        return;
    }
    let run = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output();
    let Ok(output) = run else {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("gate_scope: python3 is not installed; test skipped");
        return;
    };
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "gate_scope self-test failed:\n{text}"
    );
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output:\n{text}"
    );
}
