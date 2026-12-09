//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-uncertain"));
}

#[test]
fn user_headings_are_in_order() {
    let install = line_of("## Install");
    let example = line_of("## Example");
    let citations = line_of("## Citations and licence");
    assert!(install.is_some(), "no Install heading");
    assert!(install < example, "Install must come before Example");
    assert!(example < citations, "Example must come before Citations");
    assert!(README.contains("cargo add ricemath-uncertain"));
}

#[test]
fn has_no_repository_work_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}

#[test]
fn other_languages_come_after_the_example() {
    if let Some(other) = line_of("## Other languages") {
        assert!(line_of("## Example").is_some_and(|example| example < other));
    }
}

#[test]
fn each_language_has_a_status_and_a_document_link() {
    let languages = [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
        ("Perl", "docs/perl.md"),
        ("Excel (Office add-in)", "docs/excel.md"),
        ("Excel (XLL add-in)", "docs/excel-xll.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
    ];
    let section = README
        .split_once("\n## Other languages\n")
        .and_then(|(_, rest)| rest.split_once("\n## "))
        .map_or("", |(section, _)| section);
    let mut parts = section.split("\n### ").skip(1);
    for (title, document) in languages {
        let part = parts.next().unwrap_or("");
        assert_eq!(part.lines().next(), Some(title));
        assert!(
            part.contains("Status: complete, not yet published.")
                || part.contains("Status: complete. Install it with")
                || part.contains("Status: partial."),
            "{title} has no status"
        );
        assert!(
            part.contains(&format!("[{document}]({document})")),
            "{title} has no link"
        );
    }
    assert_eq!(parts.next(), None);
}
