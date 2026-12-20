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
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = None;
    for heading in order {
        let at = line_of(heading);
        assert!(at.is_some(), "no {heading} heading");
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    assert!(README.contains("cargo add ricemath-uncertain"));
}

#[test]
fn languages_line_and_description_come_before_install() {
    let install = line_of("## Install");
    let languages = README.lines().position(|l| l.starts_with("**Languages:**"));
    let plain = README
        .lines()
        .position(|l| l.starts_with("Every measurement has"));
    assert!(languages.is_some() && languages < plain);
    assert!(plain < install);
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
        "not yet published",
        "## Other languages",
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}

#[test]
fn release_notes_have_dates_and_the_footer_is_present() {
    let notes = README
        .split_once("\n## Release notes\n")
        .map_or("", |(_, rest)| rest);
    assert!(notes.contains("0.1.2 (2026-12-14)"));
    assert!(notes.contains("0.1.1 (2026-12-08)"));
    assert!(notes.contains("0.1.0 (2026-12-08)"));
    assert!(
        notes.find("0.1.1 (") < notes.find("0.1.0 ("),
        "newest first"
    );
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("MIT licence"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn links_are_absolute_or_inside_the_page() {
    for (at, _) in README.match_indices("](") {
        let link = README[at + 2..].split(')').next().unwrap_or("");
        assert!(
            link.starts_with("https://") || link.starts_with('#'),
            "relative link {link:?}"
        );
    }
}

#[test]
fn each_function_section_has_all_parts() {
    let functions = README
        .split_once("\n## Functions\n")
        .and_then(|(_, rest)| rest.split_once("\n## Errors\n"))
        .map_or("", |(section, _)| section);
    let mut count = 0;
    for part in functions.split("\n### `").skip(1) {
        let title = part.lines().next().unwrap_or("");
        for label in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(part.contains(label), "{title} has no {label}");
        }
        count += 1;
    }
    assert!(count >= 56, "only {count} function sections");
}

#[test]
fn signatures_are_highlighted_without_running_as_programs() {
    // A signature has no body and can use `self` outside an impl in this reference.
    for part in README.split("**Call:**").skip(1) {
        assert!(part.starts_with("\n\n```rust,ignore\n"));
        let signature = part.split("```rust,ignore\n").nth(1).unwrap();
        assert!(signature.starts_with("pub "));
    }
}

#[test]
fn tables_have_at_most_three_columns() {
    for line in README.lines().filter(|line| line.starts_with('|')) {
        let columns = line.replace("\\|", "").matches('|').count() - 1;
        assert!(columns <= 3, "{columns} columns: {line:?}");
    }
}

#[test]
fn rust_code_lines_fit_72_characters() {
    let mut rust = false;
    for line in README.lines() {
        if line.starts_with("```") {
            rust = !rust && line.starts_with("```rust");
        } else if rust {
            assert!(line.chars().count() <= 72, "long line: {line:?}");
        }
    }
}

#[test]
fn each_input_is_a_list_item_with_all_its_facts() {
    for part in README.split("**Inputs:**\n\n").skip(1) {
        for item in part.lines().take_while(|line| line.starts_with("- ")) {
            for label in [": type ", "; unit ", " Limits: "] {
                assert!(item.contains(label), "{item:?} has no {label:?}");
            }
            assert!(!item.contains(".."), "doubled full stop: {item:?}");
        }
    }
}
