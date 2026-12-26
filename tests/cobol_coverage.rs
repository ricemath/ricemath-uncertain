//! Given the C header, when the COBOL page and test programs are read, then each function has a
//! page section and a CALL in a test program, or it is a named exception with a reason.
use std::collections::BTreeSet;
use std::fs;

/// Functions that the COBOL page does not bind, each with its reason (the page repeats them).
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "format",
        "UTF-8 text in a caller byte buffer; its length comes back in a size_t",
    ),
    (
        "format_f32",
        "UTF-8 text in a caller byte buffer; takes a single-precision float",
    ),
    (
        "ratio_interval",
        "gives a result struct with a kind and two limits that may be NaN",
    ),
    (
        "ratio_interval_of",
        "takes pointers to uncertain values and gives a result struct",
    ),
    (
        "parse",
        "reads a UTF-8 byte buffer and gives error kinds with byte positions",
    ),
];

fn header_names(header: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for part in header.split("rm_uncertain_").skip(1) {
        let name: String = part
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
            .collect();
        if part[name.len()..].starts_with('(') {
            names.insert(name);
        }
    }
    names
}

/// Names of the functions that the page documents and that a test program calls.
fn covered(page: &str, programs: &str) -> BTreeSet<String> {
    header_names(&fs::read_to_string("capi/include/ricemath_uncertain.h").expect("header"))
        .into_iter()
        .filter(|n| {
            page.contains(&format!("### `rm_uncertain_{n}`"))
                && programs.contains(&format!("CALL \"rm_uncertain_{n}\""))
        })
        .collect()
}

fn missing(page: &str, programs: &str) -> Vec<String> {
    let header = header_names(&fs::read_to_string("capi/include/ricemath_uncertain.h").unwrap());
    let have = covered(page, programs);
    header
        .into_iter()
        .filter(|n| !have.contains(n) && !EXCEPTIONS.iter().any(|(e, _)| e == n))
        .collect()
}

fn programs() -> String {
    let mut all = String::new();
    for entry in fs::read_dir("cobol/tests").expect("cobol/tests") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "cob") {
            all.push_str(&fs::read_to_string(path).expect("program"));
        }
    }
    all
}

#[test]
fn every_header_function_is_in_cobol_or_an_exception() {
    let page = fs::read_to_string("cobol/README.md").expect("page");
    assert_eq!(missing(&page, &programs()), Vec::<String>::new());
}

#[test]
fn a_copy_without_a_function_fails_and_names_it() {
    let page = fs::read_to_string("cobol/README.md").expect("page");
    let copy = page.replace("### `rm_uncertain_fit_gls`", "### removed");
    assert_eq!(missing(&copy, &programs()), vec!["fit_gls".to_owned()]);
    let programs = programs().replace("CALL \"rm_uncertain_line_predict\"", "CALL \"x\"");
    assert_eq!(missing(&page, &programs), vec!["line_predict".to_owned()]);
}

#[test]
fn exceptions_are_real_and_named_on_the_page() {
    let header = header_names(&fs::read_to_string("capi/include/ricemath_uncertain.h").unwrap());
    let page = fs::read_to_string("cobol/README.md").expect("page");
    let programs = programs();
    for (name, reason) in EXCEPTIONS {
        assert_ne!(*reason, "", "exception {name} needs a reason");
        assert!(
            header.contains(*name),
            "exception {name} is not in the header"
        );
        assert!(
            !programs.contains(&format!("CALL \"rm_uncertain_{name}\"")),
            "exception {name} has a call"
        );
        assert!(
            page.contains(&format!("`rm_uncertain_{name}`")),
            "page lacks {name}"
        );
    }
}
