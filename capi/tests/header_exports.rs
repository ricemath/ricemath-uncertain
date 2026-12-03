//! The hand-written header must declare exactly the C functions exported by this crate.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

// Tokenize only what the name check needs, ignoring comments and string contents.
fn tokens(source: &str) -> Vec<String> {
    let mut chars = source.chars().peekable();
    let mut result = Vec::new();
    while let Some(ch) = chars.next() {
        if ch.is_whitespace() {
            continue;
        }
        if ch == '/' && chars.peek() == Some(&'/') {
            for next in chars.by_ref() {
                if next == '\n' {
                    break;
                }
            }
        } else if ch == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut depth = 1;
            while let Some(next) = chars.next() {
                if next == '/' && chars.peek() == Some(&'*') {
                    chars.next();
                    depth += 1;
                } else if next == '*' && chars.peek() == Some(&'/') {
                    chars.next();
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
            }
        } else if ch == '"' {
            let mut literal = String::from(ch);
            while let Some(next) = chars.next() {
                literal.push(next);
                if next == '\\' {
                    if let Some(escaped) = chars.next() {
                        literal.push(escaped);
                    }
                } else if next == '"' {
                    break;
                }
            }
            // Retain the ABI marker, but no names from documentation or literals.
            result.push(if literal == "\"C\"" {
                literal
            } else {
                String::from("string")
            });
        } else if ch.is_ascii_alphabetic() || ch == '_' {
            let mut name = String::from(ch);
            while chars
                .peek()
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
            {
                if let Some(next) = chars.next() {
                    name.push(next);
                }
            }
            result.push(name);
        } else {
            result.push(ch.to_string());
        }
    }
    result
}

fn rust_exports(source: &str) -> BTreeSet<String> {
    let tokens = tokens(source);
    let words: Vec<_> = tokens.iter().map(String::as_str).collect();
    let mut names = BTreeSet::new();
    // Visit every token, including literal exports inside statuses!.
    for offset in 0..words.len() {
        let tail = words.get(offset..).unwrap_or_default();
        match tail {
            ["pub", "extern", "\"C\"", "fn", name, "(", ..]
            | ["pub", "unsafe", "extern", "\"C\"", "fn", name, "(", ..] => {
                names.insert((*name).to_owned());
            }
            // These macros emit public extern "C" functions using their first argument.
            ["unary" | "binary" | "export", "!", "(", name, ",", ..] if *name != "$" => {
                names.insert((*name).to_owned());
            }
            ["math_unary", "!", "{", entries @ ..] => {
                for entry in entries
                    .split(|token| *token == "}")
                    .next()
                    .unwrap_or_default()
                    .windows(3)
                {
                    if let [name, "=", ">"] = entry {
                        names.insert((*name).to_owned());
                    }
                }
            }
            _ => {}
        }
    }
    names
}

fn collect_exports(directory: &Path) -> std::io::Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            names.extend(collect_exports(&path)?);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            names.extend(rust_exports(&fs::read_to_string(path)?));
        }
    }
    Ok(names)
}

fn header_declarations(header: &str) -> BTreeSet<String> {
    let header = header
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    let tokens = tokens(&header);
    let mut names = BTreeSet::new();
    for declaration in tokens.split(|token| token == ";") {
        if declaration.iter().any(|token| token == "typedef") {
            continue;
        }
        for pair in declaration.windows(2) {
            if let [name, open] = pair {
                if open == "("
                    && name
                        .chars()
                        .next()
                        .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_')
                {
                    names.insert(name.clone());
                    break;
                }
            }
        }
    }
    names
}

fn compare(exports: &BTreeSet<String>, header: &str) -> Result<(), String> {
    let declarations = header_declarations(header);
    let missing: Vec<_> = exports.difference(&declarations).collect();
    let extra: Vec<_> = declarations.difference(exports).collect();
    if missing.is_empty() && extra.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "C header/export mismatch\nmissing from header: {missing:?}\nheader declarations without exports: {extra:?}"
        ))
    }
}

const HEADER: &str = include_str!("../include/ricemath_uncertain.h");

// Given the current source and header, when names are compared, then both sets agree.
#[test]
fn header_matches_exports() -> Result<(), Box<dyn core::error::Error>> {
    let exports = collect_exports(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"))?;
    assert!(!exports.is_empty(), "no C exports found");
    compare(&exports, HEADER)?;
    Ok(())
}

// Given a header copy, when any one declaration is removed, then comparison fails with its name.
#[test]
fn missing_declaration_is_rejected() -> Result<(), Box<dyn core::error::Error>> {
    let exports = collect_exports(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"))?;
    for name in &exports {
        let altered = HEADER
            .lines()
            .filter(|line| !line.contains(&format!("{name}(")))
            .collect::<Vec<_>>()
            .join("\n");
        assert_ne!(header_declarations(&altered), header_declarations(HEADER));
        assert_eq!(
            compare(&exports, &altered),
            Err(format!(
                "C header/export mismatch\nmissing from header: [{name:?}]\nheader declarations without exports: []"
            ))
        );
    }
    Ok(())
}

// Given an extra declaration, when compared, then the diagnostic identifies the stale header name.
#[test]
fn extra_declaration_is_rejected() {
    let exports = BTreeSet::from([String::from("present")]);
    assert_eq!(
        compare(&exports, "void present(void); void stale(void);"),
        Err(String::from(
            "C header/export mismatch\nmissing from header: []\nheader declarations without exports: [\"stale\"]"
        ))
    );
}

// Given a new C export, when the header is unchanged, then its missing declaration is reported.
#[test]
fn new_export_is_rejected() -> Result<(), Box<dyn core::error::Error>> {
    let mut exports = collect_exports(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"))?;
    compare(&exports, HEADER)?;
    exports.extend(rust_exports(
        r#"pub unsafe extern "C" fn newly_added_export() {}"#,
    ));
    assert_eq!(
        compare(&exports, HEADER),
        Err(String::from(
            "C header/export mismatch\nmissing from header: [\"newly_added_export\"]\nheader declarations without exports: []"
        ))
    );
    Ok(())
}

// Given missing and stale declarations, when compared, then both sorted differences are reported.
#[test]
fn missing_and_extra_declarations_are_reported_together() {
    let exports = BTreeSet::from(["z_missing", "present", "a_missing"].map(String::from));
    assert_eq!(
        compare(
            &exports,
            "void z_stale(void); void present(void); void a_stale(void);"
        ),
        Err(String::from(
            "C header/export mismatch\nmissing from header: [\"a_missing\", \"z_missing\"]\nheader declarations without exports: [\"a_stale\", \"z_stale\"]"
        ))
    );
}

#[test]
fn parsers_ignore_comments_strings_and_callbacks() {
    assert_eq!(
        rust_exports(
            r#"
        // pub extern "C" fn comment() {}
        const DOC: &str = "pub extern \"C\" fn string() {}";
        pub extern "C" fn direct() {}
        pub unsafe extern "C" fn checked() {}
        unsafe extern "C" fn callback() {}
        pub extern "Rust" fn rust_abi() {}
        export!(generic_export, f64, op; "doc");
        unary!(unary_export, f64, op; "doc");
        binary!(binary_export, f64, op; "doc");
        math_unary! { math_export => op, }
    "#
        ),
        BTreeSet::from(
            [
                "direct",
                "checked",
                "generic_export",
                "unary_export",
                "binary_export",
                "math_export"
            ]
            .map(String::from)
        )
    );
    assert_eq!(
        header_declarations(
            "/* void comment(void); */ typedef double (*callback)(double);\nconst char *\n direct(void); // void hidden(void);\nvoid checked(\nvoid\n);"
        ),
        BTreeSet::from([String::from("direct"), String::from("checked")])
    );
}
