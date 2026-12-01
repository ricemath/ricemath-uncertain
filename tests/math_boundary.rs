//! Keep platform-dependent transcendental operations out of scalar callers.
#![expect(
    clippy::items_after_statements,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[test]
fn transcendental_calls_stay_in_math_module() {
    let names = [
        "exp", "exp2", "exp_m1", "ln", "ln_1p", "log", "log2", "log10", "sqrt", "cbrt", "powi",
        "powf", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh",
        "asinh", "acosh", "atanh", "hypot", "exp10", "sin_cos",
    ];
    fn inspect(path: &std::path::Path, names: &[&str]) {
        for entry in std::fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                inspect(&path, names);
            } else if path.extension().is_some_and(|ext| ext == "rs")
                && path != std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/math.rs")
            {
                let source = std::fs::read_to_string(&path).unwrap();
                let mut tokens = Vec::new();
                let mut word = String::new();
                for c in source.chars().chain(core::iter::once(' ')) {
                    if c.is_alphanumeric() || c == '_' {
                        word.push(c);
                    } else {
                        if !word.is_empty() {
                            tokens.push(core::mem::take(&mut word));
                        }
                        if !c.is_whitespace() {
                            tokens.push(c.to_string());
                        }
                    }
                }
                for window in tokens.windows(3) {
                    assert!(
                        !(window[0] == "."
                            && names.contains(&window[1].as_str())
                            && (window[2] == "(" || window[2] == ":")),
                        "{}: forbidden scalar method {}",
                        path.display(),
                        window[1]
                    );
                    assert!(
                        !(window[0] == "libm" && window[1] == ":" && window[2] == ":"),
                        "{}: libm outside math boundary",
                        path.display()
                    );
                }
                for window in tokens.windows(4) {
                    assert!(
                        !(window[0] == "f64"
                            && window[1] == ":"
                            && window[2] == ":"
                            && names.contains(&window[3].as_str())),
                        "{}: qualified scalar method",
                        path.display()
                    );
                }
            }
        }
    }
    inspect(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &names,
    );
}
