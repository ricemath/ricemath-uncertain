//! Core snapshot checks that start python3 and read the repository (vendor/, Cargo.lock).
//! This file is left out of the crate package (Cargo.toml `include`); tools/gate.sh runs it.
#![cfg(test)]

use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn checker(args: &[&str]) -> bool {
    Command::new("python3")
        .arg("-I")
        .arg("tools/check_core_snapshot.py")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .unwrap()
        .success()
}

#[test]
fn core_snapshot_is_valid_and_has_one_package() {
    if !tool_present("python3", "--version") {
        return;
    }
    assert!(checker(&[]));
    assert!(checker(&["--self-test"]));
    // A changed copy under target/ must fail.
    let dir = format!(
        "{}/target/propagate_snapshot_copy",
        env!("CARGO_MANIFEST_DIR")
    );
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let src = format!(
        "{}/vendor/generated/ricemath-core",
        env!("CARGO_MANIFEST_DIR")
    );
    for entry in std::fs::read_dir(&src).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            std::fs::copy(
                &path,
                format!("{dir}/{}", path.file_name().unwrap().to_str().unwrap()),
            )
            .unwrap();
        }
    }
    std::fs::create_dir_all(format!("{dir}/src")).unwrap();
    for entry in std::fs::read_dir(format!("{src}/src")).unwrap() {
        let path = entry.unwrap().path();
        std::fs::copy(
            &path,
            format!("{dir}/src/{}", path.file_name().unwrap().to_str().unwrap()),
        )
        .unwrap();
    }
    assert!(checker(&[&dir]), "an unchanged copy passes");
    std::fs::write(format!("{dir}/NOTICE"), "changed").unwrap();
    assert!(!checker(&[&dir]), "a changed copy fails");
    std::fs::remove_dir_all(&dir).unwrap();
    let lock =
        std::fs::read_to_string(format!("{}/Cargo.lock", env!("CARGO_MANIFEST_DIR"))).unwrap();
    assert_eq!(lock.matches("name = \"ricemath-core\"").count(), 1);
}
