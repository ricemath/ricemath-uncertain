//! Checks the printed results of docs/pages/examples.md against the library.
//!
//! The page is outside the package. When its folder is absent (for example in the
//! unpacked crate), the tests print a message and pass.

#![cfg(feature = "alloc")]

use ricemath_uncertain::{Uncertain, UncertainError};
use std::path::PathBuf;

const PAGE: &str = "docs/pages/examples.md";

/// Computes the printed result of each example, in the order of the page.
fn computed_results() -> Result<Vec<(&'static str, String)>, UncertainError> {
    // Example: area of a board.
    let length = Uncertain::new(10.0, 0.5)?;
    let width = Uncertain::new(3.0, 0.2)?;
    let area = &length * &width;
    let board = format!(
        "area = {:.2} m2, standard deviation = {:.2} m2",
        area.nominal(),
        area.std_dev()
    );

    // Example: natural log of a ratio.
    let ratio = Uncertain::new(2.0, 0.125)?;
    let logarithm = ratio.ln();
    let log = format!(
        "ln(ratio) = {:.4} +/- {:.4}",
        logarithm.nominal(),
        logarithm.std_dev()
    );

    // Example: side of a square plate.
    let plate = Uncertain::new(16.0, 0.4)?;
    let side = plate.sqrt();
    let square = format!("side = {:.4} m +/- {:.4} m", side.nominal(), side.std_dev());

    Ok(vec![
        ("## Find the area of a board", board),
        ("## Find the natural log of a ratio", log),
        ("## Find the side of a square plate from its area", square),
    ])
}

/// Returns the first text fence block after the heading, without its fences.
fn printed_block<'a>(page: &'a str, heading: &str) -> Option<&'a str> {
    let start = page.find(heading)? + heading.len();
    let rest = &page[start..];
    let open = rest.find("```text\n")? + "```text\n".len();
    let body = &rest[open..];
    let close = body.find("\n```")?;
    Some(&body[..close])
}

/// Returns the faults of the page against the computed results: a missing block or a wrong number.
fn check_page(page: &str) -> Result<usize, String> {
    let results = computed_results().map_err(|e| format!("{e:?}"))?;
    let mut checked = 0;
    for (heading, expected) in &results {
        let printed =
            printed_block(page, heading).ok_or_else(|| format!("no text block after {heading}"))?;
        if printed != expected {
            return Err(format!(
                "{heading}: page says {printed:?}, library gives {expected:?}"
            ));
        }
        checked += 1;
    }
    Ok(checked)
}

fn page_text() -> Option<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").is_dir() {
        println!("worked examples: docs/pages is not in this copy; skipped");
        return None;
    }
    let text = std::fs::read_to_string(root.join(PAGE)).ok();
    if text.is_none() {
        println!("worked examples: {PAGE} is not in this copy; skipped");
    }
    text
}

#[test]
fn every_printed_result_matches_the_library() {
    let Some(page) = page_text() else { return };
    assert_eq!(check_page(&page), Ok(3));
}

#[test]
fn each_example_has_rust_and_python_blocks() {
    let Some(page) = page_text() else { return };
    let rust = page.matches("```rust\n").count();
    let python = page.matches("```python\n").count();
    let text = page.matches("```text\n").count();
    assert!(
        rust >= 3 && python >= 3 && text >= 3,
        "rust {rust}, python {python}, text {text}"
    );
}

#[test]
fn a_wrong_number_in_an_example_fails_the_check() {
    let Some(page) = page_text() else { return };
    let wrong = page.replacen("area = 30.00 m2", "area = 30.01 m2", 1);
    assert_ne!(wrong, page, "the test must change the page");
    assert!(check_page(&wrong).is_err());
}
