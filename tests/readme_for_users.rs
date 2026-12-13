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
fn languages_line_and_description_come_before_install() {
    let languages = README
        .lines()
        .position(|line| line.starts_with("**Languages:**"));
    let install = line_of("## Install");
    assert!(languages.is_some(), "no Languages line");
    assert!(languages < install, "Languages must come before Install");
    assert!(README.contains("Every measurement has a small error."));
    let plain = README.find("Every measurement has a small error.");
    assert!(
        plain < README.find("\n## Install"),
        "description must come before Install"
    );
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
    let mut last = 0;
    for heading in order {
        let at = line_of(heading).unwrap_or_else(|| panic!("no {heading} heading"));
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    assert!(README.contains("cargo add ricemath-uncertain"));
}

#[test]
fn old_sections_are_gone() {
    for heading in [
        "## Other languages",
        "## Example",
        "## Citations and licence",
    ] {
        assert!(
            line_of(heading).is_none(),
            "{heading} must not be in README.md"
        );
    }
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
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}

#[test]
fn every_public_function_has_a_complete_section() {
    let functions = [
        "covariance",
        "correlation",
        "covariance_matrix",
        "correlated_values",
        "erf",
        "erfc",
        "gamma",
        "monte_carlo",
        "add_batch",
        "sub_batch",
        "mul_batch",
        "div_batch",
        "covariance_batch",
        "variance_batch",
        "batch_kernel",
    ];
    for function in functions {
        let heading = format!("### `{function}`");
        let (_, rest) = README
            .split_once(&format!("\n{heading}\n"))
            .unwrap_or_else(|| panic!("no section for {function}"));
        let section = rest.split("\n### ").next().unwrap_or("");
        for label in [
            "**In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(section.contains(label), "{function}: no {label}");
        }
    }
}

#[test]
fn has_release_notes_with_dates_and_the_footer() {
    assert!(README.contains("(2026-12-08)"));
    assert!(README.contains("CHANGELOG.md"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn links_are_absolute_or_inside_the_page() {
    for part in README.split("](").skip(1) {
        let target = part.split(')').next().unwrap_or("");
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "relative link: {target}"
        );
    }
}
