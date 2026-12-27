//! Given a Linux build of the C library, when it is read and linked by full path, then its SONAME is the short name and a program needs only that name.
#![cfg(all(test, target_os = "linux"))]

use std::path::PathBuf;
use std::process::Command;
use std::{env, fs};

const SHORT: &str = "libricemath_uncertain_capi.so";

fn built_library() -> PathBuf {
    let target = env::var("CARGO_TARGET_DIR").map_or_else(
        |_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target"),
        PathBuf::from,
    );
    let release = target.join("release").join(SHORT);
    let debug = target.join("debug").join(SHORT);
    if release.exists() {
        release
    } else {
        assert!(
            debug.exists(),
            "build the shared library first: {}",
            release.display()
        );
        debug
    }
}

/// Entries of the NEEDED list (`readelf -d`).
fn needed(path: &PathBuf) -> Result<Vec<String>, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| format!("readelf runs: {e}"))?;
    if !out.status.success() {
        return Err(format!("readelf failed on {}", path.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split("Shared library: [").nth(1))
        .filter_map(|rest| rest.split(']').next())
        .map(str::to_owned)
        .collect())
}

#[test]
fn soname_is_the_short_name() -> Result<(), String> {
    let lib = built_library();
    let out = Command::new("readelf")
        .arg("-d")
        .arg(&lib)
        .output()
        .map_err(|e| format!("readelf runs: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let soname = text
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| l.split("Library soname: [").nth(1))
        .and_then(|rest| rest.split(']').next())
        .ok_or("the library has no SONAME")?;
    assert_eq!(soname, SHORT);
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() -> Result<(), String> {
    let lib = built_library();
    let dir = env::temp_dir().join(format!("soname-test-{}", std::process::id()));
    fs::create_dir_all(&dir).map_err(|e| format!("temp dir: {e}"))?;
    let src = dir.join("main.c");
    let exe = dir.join("main");
    fs::write(&src, "int main(void) { return 0; }\n")
        .map_err(|e| format!("write source: {e}"))?;
    let status = Command::new("cc")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&exe)
        .status()
        .map_err(|e| format!("cc runs: {e}"))?;
    assert!(status.success(), "cc failed");
    let names = needed(&exe)?;
    assert!(
        names.iter().any(|n| n == SHORT),
        "NEEDED has no short name: {names:?}"
    );
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {names:?}"
    );
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn workflow_checks_the_name_and_runs_a_relocated_library() -> Result<(), String> {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.github/workflows/c-release.yml"
    ))
    .map_err(|e| format!("c-release.yml is readable: {e}"))?;
    assert!(text.contains("name: Check the name of the staged shared library"));
    assert!(text.contains("readelf -d \"$PACKAGE/lib/$SHARED\""));
    assert!(text.contains("name: Run the staged library from a folder with no build folder"));
    assert!(text.contains("mv \"target/$TARGET/release\" \"target/moved-release-$TARGET\""));
    Ok(())
}
