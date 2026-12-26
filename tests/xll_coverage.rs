//! Given the C header, when the XLL list is read, then each function is a UDF row or a named exception.
use std::collections::BTreeSet;
use std::fs;

/// Functions that the XLL cannot offer, each with its reason (the page `docs/excel-xll.md` repeats them).
const EXCEPTIONS: &[(&str, &str)] = &[
    ("ratio_interval", "six arguments and a result struct"),
    ("ratio_interval_of", "pointer arguments and a result struct"),
    ("fit_gls", "more than two arguments; UDFs take two ranges"),
    ("fit_linear_model", "more than two arguments"),
    (
        "fit_line_bayes",
        "more than two arguments and an options struct",
    ),
    ("fit_line_bces", "more than two arguments"),
    ("fit_line_scatter", "more than two arguments"),
    ("fit_line_scatter_ml", "more than two arguments"),
    ("fit_line_weighted", "more than two arguments"),
    ("fit_line_york", "more than two arguments"),
    ("fit_polynomial", "more than two arguments"),
    ("line_chi2", "more than two arguments"),
    ("line_ln_likelihood", "more than two arguments"),
    ("line_predict", "three arguments"),
    ("line_scatter_at_chi2", "more than two arguments"),
    (
        "weighted_mean_correlated",
        "needs a covariance matrix as third argument",
    ),
    ("weighted_mean_of", "needs a settings argument"),
    ("weighted_mean_scaled", "needs a scale argument"),
    ("weights_of_mean", "needs a settings argument"),
    ("format", "text in a caller buffer"),
    ("format_f32", "text in a caller buffer"),
    ("parse", "text in a caller buffer"),
    ("new", "handles do not exist in a cell"),
    ("exact", "handles do not exist in a cell"),
    ("clone", "handles do not exist in a cell"),
    ("free", "handles do not exist in a cell"),
    ("nominal", "handles do not exist in a cell"),
    ("variance", "handles do not exist in a cell"),
    ("derivative", "handles do not exist in a cell"),
    ("fit_parameters", "handles do not exist in a cell"),
    ("monte_carlo", "takes a callback"),
    ("version", "C caller text"),
    ("status_name", "C caller text"),
    ("combine_work_len", "work memory size for a C caller"),
    ("fit_work_len_gls", "work memory size for a C caller"),
    ("fit_work_len_normal", "work memory size for a C caller"),
    ("line_bayes_work_len", "work memory size for a C caller"),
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

fn list_names(list: &str) -> BTreeSet<String> {
    list.lines()
        .filter_map(|line| line.strip_prefix("UDF("))
        .filter_map(|rest| rest.split(',').next())
        .map(str::to_owned)
        .collect()
}

/// Names of header functions that are neither a row nor an exception.
fn missing(header: &str, list: &str) -> Vec<String> {
    let rows = list_names(list);
    header_names(header)
        .into_iter()
        .filter(|name| !rows.contains(name) && !EXCEPTIONS.iter().any(|(e, _)| e == name))
        .collect()
}

#[test]
fn every_header_function_is_a_row_or_an_exception() {
    let header = fs::read_to_string("capi/include/ricemath_uncertain.h").expect("header");
    let list = fs::read_to_string("excel-xll/src/udf_list.h").expect("list");
    assert_eq!(missing(&header, &list), Vec::<String>::new());
}

#[test]
fn a_copy_without_a_function_fails_and_names_it() {
    let header = fs::read_to_string("capi/include/ricemath_uncertain.h").expect("header");
    let list = fs::read_to_string("excel-xll/src/udf_list.h").expect("list");
    let copy: Vec<&str> = list
        .lines()
        .filter(|l| !l.starts_with("UDF(hypot,"))
        .collect();
    let copy = copy.join("\n");
    assert_eq!(missing(&header, &copy), vec!["hypot".to_owned()]);
}

#[test]
fn exceptions_are_real_and_named_on_the_page() {
    let header = names_of_header();
    let list = list_names(&fs::read_to_string("excel-xll/src/udf_list.h").expect("list"));
    let page = fs::read_to_string("docs/excel-xll.md").expect("page");
    for (name, reason) in EXCEPTIONS {
        assert_ne!(*reason, "", "exception {name} needs a reason");
        assert!(
            header.contains(*name),
            "exception {name} is not in the header"
        );
        assert!(!list.contains(*name), "exception {name} has a row");
        assert!(page.contains(&format!("`{name}`")), "page lacks {name}");
    }
}

fn names_of_header() -> BTreeSet<String> {
    header_names(&fs::read_to_string("capi/include/ricemath_uncertain.h").expect("header"))
}
