//! Given a Linux build of the C library, when it is read and linked by full path, then its SONAME is the short name and a program needs only that name.
#![cfg(all(test, target_os = "linux"))]

use std::path::PathBuf;
use std::process::Command;
use std::{env, fs};

const SHORT: &str = "libricemath_uncertain_capi.so";

/// The folders where the shared library may be: the target folder, with and without the
/// folder of the target triple, then the release folder (Alpine and emulated builds differ).
fn library_candidates() -> Vec<PathBuf> {
    let target = env::var("CARGO_TARGET_DIR").map_or_else(
        |_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target"),
        PathBuf::from,
    );
    let triple = env!("RICEMATH_BUILD_TARGET");
    vec![
        target.join("release").join(SHORT),
        target.join(triple).join("release").join(SHORT),
        target.join("debug").join(SHORT),
        target.join(triple).join("debug").join(SHORT),
    ]
}

fn built_library() -> Option<PathBuf> {
    library_candidates().into_iter().find(|p| p.exists())
}

/// Given no shared library, when the test runs on musl or on a system that is not the build
/// machine, then the test prints one line and ends; otherwise a missing library is an error.
fn library_or_skip() -> Result<Option<PathBuf>, String> {
    if let Some(lib) = built_library() {
        return Ok(Some(lib));
    }
    let triple = env!("RICEMATH_BUILD_TARGET");
    let host = env!("RICEMATH_BUILD_HOST");
    let musl = cfg!(target_env = "musl");
    let emulated = !triple.is_empty() && triple != host;
    if musl || emulated {
        // Written through io::Write, not the print macros: the project denies print_stdout and print_stderr.
        let line = format!(
            "soname test skipped: no shared library on this system (target {triple}, musl {musl})\n"
        );
        let _ = std::io::Write::write_all(&mut std::io::stderr(), line.as_bytes());
        return Ok(None);
    }
    let names: Vec<String> = library_candidates()
        .iter()
        .map(|p| p.display().to_string())
        .collect();
    Err(format!(
        "build the shared library first, looked in: {names:?}"
    ))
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
    let Some(lib) = library_or_skip()? else {
        return Ok(());
    };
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
    let Some(lib) = library_or_skip()? else {
        return Ok(());
    };
    let dir = env::temp_dir().join(format!("soname-test-{}", std::process::id()));
    fs::create_dir_all(&dir).map_err(|e| format!("temp dir: {e}"))?;
    let src = dir.join("main.c");
    let exe = dir.join("main");
    fs::write(&src, "int main(void) { return 0; }\n").map_err(|e| format!("write source: {e}"))?;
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
