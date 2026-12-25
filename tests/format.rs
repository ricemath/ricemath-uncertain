//! Text of a value with its uncertainty: replay of `tests/fixtures/format.json` (made by
//! `tools/oracle/gen_format.py`), the five example texts, round trips, 60 parser texts and
//! 20 invalid texts with their error positions.
#![cfg(feature = "alloc")]
#![expect(
    clippy::approx_constant,
    reason = "3.1415 is the documented example text"
)]
use ricemath_uncertain::Uncertain;
use ricemath_uncertain::format::{
    Digits, Exponent, FormatError, FormatOptions, ParseErrorKind, ParseOptions, Style,
    format_uncertain, format_uncertain_f32, parse_uncertain, write_uncertain,
};
use serde_json::Value;

fn style(s: &str) -> Style {
    match s {
        "PlusMinus" => Style::PlusMinus,
        "PlusMinusSign" => Style::PlusMinusSign,
        "Parenthesis" => Style::Parenthesis,
        "Latex" => Style::Latex,
        _ => Style::Percent,
    }
}

fn exponent(s: &str) -> Exponent {
    match s {
        "Auto" => Exponent::Auto,
        "Never" => Exponent::Never,
        "Always" => Exponent::Always,
        _ => Exponent::Engineering,
    }
}

fn digits(n: u64) -> Digits {
    match n {
        1 => Digits::One,
        2 => Digits::Two,
        _ => Digits::Three,
    }
}

fn opts(s: Style, d: Digits, e: Exponent, sign: bool) -> FormatOptions {
    FormatOptions {
        digits: d,
        style: s,
        exponent: e,
        always_sign: sign,
    }
}

fn cases() -> Vec<Value> {
    let path = format!("{}/tests/fixtures/format.json", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).expect("fixture");
    text.lines()
        .skip(1)
        .map(|l| serde_json::from_str(l).expect("json"))
        .collect()
}

#[test]
fn given_generated_cases_when_formatted_then_text_equals_the_oracle() {
    let all = cases();
    assert!(all.len() >= 300);
    for c in &all {
        let o = opts(
            style(c["style"].as_str().unwrap()),
            digits(c["digits"].as_u64().unwrap()),
            exponent(c["exponent"].as_str().unwrap()),
            c["always_sign"].as_bool().unwrap(),
        );
        let got = format_uncertain(c["v"].as_f64().unwrap(), c["u"].as_f64().unwrap(), &o).unwrap();
        assert_eq!(got, c["text"].as_str().unwrap(), "case {c}");
    }
}

#[test]
fn given_generated_cases_when_written_and_parsed_then_the_rounded_numbers_come_back() {
    for c in cases() {
        if c["style"] == "Percent" {
            continue;
        }
        let text = c["text"].as_str().unwrap();
        let (v, u) = parse_uncertain(text, &ParseOptions::default()).unwrap();
        let rv: f64 = c["rv"].as_str().unwrap().parse().unwrap();
        let ru: f64 = c["ru"].as_str().unwrap().parse().unwrap();
        assert_eq!(v.to_bits(), rv.to_bits(), "value of {text}");
        assert_eq!(u.to_bits(), ru.to_bits(), "uncertainty of {text}");
    }
}

#[test]
fn given_the_five_example_texts_when_formatted_then_they_are_exact() {
    let d = FormatOptions::default();
    let one = |s, e, sign| opts(s, Digits::One, e, sign);
    assert_eq!(format_uncertain(0.2, 0.01, &d).unwrap(), "0.200+/-0.010");
    assert_eq!(
        format_uncertain(0.2, 0.01, &one(Style::PlusMinus, Exponent::Auto, false)).unwrap(),
        "0.20+/-0.01"
    );
    assert_eq!(
        format_uncertain(0.2, 0.01, &one(Style::PlusMinus, Exponent::Always, false)).unwrap(),
        "(2.0+/-0.1)e-01"
    );
    assert_eq!(
        format_uncertain(0.2, 0.01, &one(Style::Parenthesis, Exponent::Auto, true)).unwrap(),
        "+0.20(1)"
    );
    assert_eq!(format_uncertain(3.1415, 0.0, &d).unwrap(), "3.1415+/-0");
}

#[test]
fn given_documented_forms_when_formatted_then_they_match() {
    let d = FormatOptions::default();
    let f = |v, u, s, e| format_uncertain(v, u, &opts(s, Digits::Two, e, false)).unwrap();
    assert_eq!(
        f(1.234, 0.056, Style::PlusMinus, Exponent::Auto),
        "1.234+/-0.056"
    );
    assert_eq!(
        f(1.234, 0.056, Style::PlusMinusSign, Exponent::Auto),
        "1.234 ± 0.056"
    );
    assert_eq!(
        f(1.234, 0.056, Style::Parenthesis, Exponent::Auto),
        "1.234(56)"
    );
    assert_eq!(
        f(1.234, 0.056, Style::Latex, Exponent::Auto),
        "1.234 \\pm 0.056"
    );
    assert_eq!(
        f(1.234, 0.056, Style::Percent, Exponent::Auto),
        "1.234 ± 4.5 %"
    );
    assert_eq!(
        f(123_400.0, 5600.0, Style::PlusMinus, Exponent::Always),
        "(1.234+/-0.056)e+05"
    );
    assert_eq!(
        f(123_400.0, 5600.0, Style::Latex, Exponent::Always),
        "(1.234 \\pm 0.056) \\times 10^{5}"
    );
    assert_eq!(
        f(123_400.0, 5600.0, Style::Parenthesis, Exponent::Always),
        "1.234(56)e+05"
    );
    assert_eq!(
        f(12.3, 1.5, Style::Parenthesis, Exponent::Auto),
        "12.3(1.5)"
    );
    assert_eq!(
        f(0.5, 0.0996, Style::PlusMinus, Exponent::Auto),
        "0.50+/-0.10"
    );
    assert_eq!(
        f(0.125, 0.125, Style::PlusMinus, Exponent::Auto),
        "0.12+/-0.12"
    );
    assert_eq!(
        format_uncertain(1e-7, 2e-8, &d).unwrap(),
        "(1.00+/-0.20)e-07"
    );
    assert_eq!(
        f(1234.0, 56.0, Style::PlusMinus, Exponent::Engineering),
        "(1.234+/-0.056)e+03"
    );
}

#[test]
fn given_special_values_when_formatted_then_text_follows_the_rules() {
    let d = FormatOptions::default();
    let f = |v, u| format_uncertain(v, u, &d).unwrap();
    assert_eq!(f(-0.0, 0.0), "-0+/-0");
    assert_eq!(f(0.5, f64::NAN), "0.5+/-nan");
    assert_eq!(f(0.5, f64::INFINITY), "0.5+/-inf");
    assert_eq!(f(f64::NAN, 0.5), "nan+/-0.50");
    assert_eq!(f(f64::INFINITY, 0.5), "inf+/-0.50");
    assert_eq!(f(f64::NEG_INFINITY, 0.0), "-inf+/-0");
    assert_eq!(f(-0.0, 0.5), "-0.00+/-0.50");
    assert_eq!(f(1e300, 0.0), "1e300+/-0");
    assert_eq!(format_uncertain_f32(0.1, 0.0, &d).unwrap(), "0.1+/-0");
    assert_eq!(
        format_uncertain(1.0, -0.5, &d),
        Err(FormatError::NegativeUncertainty)
    );
    assert_eq!(
        format_uncertain(1.0, -1e-300, &d),
        Err(FormatError::NegativeUncertainty)
    );
}

#[test]
fn given_a_fixed_buffer_writer_when_written_then_no_allocation_is_needed() {
    struct Slot {
        b: [u8; 64],
        n: usize,
    }
    impl core::fmt::Write for Slot {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            let end = self.n + s.len();
            self.b
                .get_mut(self.n..end)
                .ok_or(core::fmt::Error)?
                .copy_from_slice(s.as_bytes());
            self.n = end;
            Ok(())
        }
    }
    let mut w = Slot { b: [0; 64], n: 0 };
    write_uncertain(&mut w, 1.234, 0.056, &FormatOptions::default()).unwrap();
    assert_eq!(&w.b[..w.n], b"1.234+/-0.056");
    let mut small = Slot { b: [0; 64], n: 60 };
    assert_eq!(
        write_uncertain(&mut small, 1.234, 0.056, &FormatOptions::default()),
        Err(FormatError::Write)
    );
}

#[test]
fn given_an_uncertain_when_displayed_and_parsed_then_the_default_form_is_used() {
    let x = Uncertain::new(1.234, 0.056).unwrap();
    assert_eq!(x.to_string(), "1.234+/-0.056");
    let y: Uncertain = "1.234(56)".parse().unwrap();
    assert_eq!(y.nominal(), 1.234);
    assert_eq!(y.std_dev(), 0.056);
    assert!("1.0+/-nan".parse::<Uncertain>().is_err());
    assert_eq!(
        "".parse::<Uncertain>().unwrap_err().kind,
        ParseErrorKind::Empty
    );
}

fn p(t: &str) -> (f64, f64) {
    parse_uncertain(t, &ParseOptions::default()).unwrap()
}

#[test]
fn given_sixty_texts_when_parsed_then_value_and_uncertainty_are_exact() {
    let table: [(&str, &str, &str); 61] = [
        ("1.234+/-0.056", "1.234", "0.056"),
        ("1.234 +/- 0.056", "1.234", "0.056"),
        ("1.234+/-0.056", "1.234", "0.056"),
        ("1.234 +- 0.056", "1.234", "0.056"),
        ("1.234+-0.056", "1.234", "0.056"),
        ("1.234 ± 0.056", "1.234", "0.056"),
        ("1.234±0.056", "1.234", "0.056"),
        ("1.234 \\pm 0.056", "1.234", "0.056"),
        ("1.234\\pm0.056", "1.234", "0.056"),
        ("1.234(56)", "1.234", "0.056"),
        ("1.234 (56)", "1.234", "0.056"),
        ("1.234(5.6)", "1.234", "5.6"),
        ("1.234(56)e5", "123400", "5600"),
        ("1.234(56)e+05", "123400", "5600"),
        ("1.234(56)E-2", "0.01234", "0.00056"),
        ("1.234(56) e5", "123400", "5600"),
        ("(1.234 +/- 0.056)e5", "123400", "5600"),
        ("(1.234+/-0.056)e+05", "123400", "5600"),
        ("(1.234 ± 0.056) × 10^5", "123400", "5600"),
        ("(1.234 ± 0.056)×10^5", "123400", "5600"),
        ("(1.234 \\pm 0.056) \\times 10^{5}", "123400", "5600"),
        (
            "(1.234 \\pm 0.056) \\times 10^{-5}",
            "0.00001234",
            "0.00000056",
        ),
        ("(1.234 +/- 0.056) x 10^3", "1234", "56"),
        ("(1.234 +/- 0.056) * 10^3", "1234", "56"),
        ("( 1.234 +/- 0.056 ) e3", "1234", "56"),
        ("(1.234e1 +/- 0.056e1)e1", "123.4", "5.6"),
        ("1.234e5 +/- 5.6e3", "123400", "5600"),
        ("1.234e5+/-5.6e3", "123400", "5600"),
        ("1.234E5 ± 5.6E3", "123400", "5600"),
        ("1.234e-5 +/- 5.6e-7", "0.00001234", "0.00000056"),
        ("1.234", "1.234", "0"),
        ("  1.234  ", "1.234", "0"),
        ("-1.234", "-1.234", "0"),
        ("+1.234", "1.234", "0"),
        ("-1.234+/-0.056", "-1.234", "0.056"),
        ("+1.234(56)", "1.234", "0.056"),
        ("-1.234(56)", "-1.234", "0.056"),
        ("-0.0 +/- 0.5", "-0.0", "0.5"),
        ("0.20(1)", "0.2", "0.01"),
        ("0.200+/-0.010", "0.2", "0.01"),
        ("(2.0+/-0.1)e-01", "0.2", "0.01"),
        ("3.1415+/-0", "3.1415", "0"),
        ("3.1415 ± 0", "3.1415", "0"),
        ("12.3(1.5)", "12.3", "1.5"),
        ("12.30(1.50)", "12.3", "1.5"),
        (".5 +/- .25", "0.5", "0.25"),
        ("5. +/- 2.", "5", "2"),
        ("1e300 +/- 1e298", "1e300", "1e298"),
        ("1(5)e-300", "1e-300", "5e-300"),
        ("5e-324 +/- 5e-324", "5e-324", "5e-324"),
        ("1.7976931348623157e308+/-0", "1.7976931348623157e308", "0"),
        ("0.1+/-0.2", "0.1", "0.2"),
        ("100(5)", "100", "5"),
        ("100(5)e1", "1000", "50"),
        ("1.234 ± 4.5 %", "1.234", "0.05553"),
        ("200 +/- 10 %", "200", "20"),
        ("1.234e5 ± 5 %", "123400", "6170"),
        ("1.0 +/- 0", "1", "0"),
        ("12(3)", "12", "3"),
        ("0.0123(4)", "0.0123", "0.0004"),
        ("\t1.5 +/-\n0.5 ", "1.5", "0.5"),
    ];
    for (text, v, u) in table {
        let (gv, gu) = p(text);
        let (ev, eu): (f64, f64) = (v.parse().unwrap(), u.parse().unwrap());
        assert_eq!(gv.to_bits(), ev.to_bits(), "value of {text:?}");
        if text.contains('%') {
            assert!((gu - eu).abs() <= eu * 1e-3, "percent of {text:?}: {gu}");
        } else {
            assert_eq!(gu.to_bits(), eu.to_bits(), "uncertainty of {text:?}");
        }
    }
}

#[test]
fn given_nan_and_inf_texts_when_parsed_then_they_read_back() {
    let (v, u) = p("nan+/-0.50");
    assert!(v.is_nan());
    assert_eq!(u, 0.5);
    let (v, u) = p("-inf +/- 1");
    assert_eq!((v, u), (f64::NEG_INFINITY, 1.0));
    let (v, u) = p("0.5+/-inf");
    assert_eq!((v, u), (0.5, f64::INFINITY));
    assert!(p("0.5+/-nan").1.is_nan());
}

#[test]
fn given_a_plain_number_when_implied_last_digit_then_uncertainty_is_one_unit_there() {
    let o = ParseOptions {
        implied_last_digit: true,
    };
    assert_eq!(parse_uncertain("1.234", &o).unwrap(), (1.234, 0.001));
    assert_eq!(parse_uncertain("1.5e3", &o).unwrap(), (1500.0, 100.0));
    assert_eq!(parse_uncertain("12", &o).unwrap(), (12.0, 1.0));
    assert_eq!(parse_uncertain("1.234+/-0.1", &o).unwrap(), (1.234, 0.1));
}

#[test]
fn given_twenty_invalid_texts_when_parsed_then_the_error_has_kind_and_position() {
    use ParseErrorKind as K;
    let table: [(&str, K, usize); 20] = [
        ("", K::Empty, 0),
        ("   ", K::Empty, 0),
        ("1.2.3", K::TwoDecimalPoints, 3),
        ("1.2+/-0.3.4", K::TwoDecimalPoints, 9),
        ("1.234(56", K::MissingCloseParen, 8),
        ("(1.2+/-0.3", K::MissingCloseParen, 10),
        ("1.2+/--0.3", K::NegativeUncertainty, 6),
        ("1.2(-5)", K::NegativeUncertainty, 4),
        ("1.0 ± -2", K::NegativeUncertainty, 7),
        ("1.2+/-0.3 x", K::TrailingText, 10),
        ("1.2 3", K::TrailingText, 4),
        ("1.2(3)(4)", K::TrailingText, 6),
        ("1.2+/-0.3)", K::TrailingText, 9),
        ("abc", K::UnexpectedChar, 0),
        ("+", K::NoDigits, 1),
        ("1.2+/-", K::NoDigits, 6),
        ("1e", K::BadExponent, 1),
        ("(1.2 0.3)", K::UnexpectedChar, 5),
        ("(1.2+/-0.3)e", K::BadExponent, 11),
        ("(", K::NoDigits, 1),
    ];
    for (text, kind, pos) in table {
        let e = parse_uncertain(text, &ParseOptions::default()).unwrap_err();
        assert_eq!((e.kind, e.pos), (kind, pos), "text {text:?}");
    }
    let long = "1".repeat(1500);
    let e = parse_uncertain(&long, &ParseOptions::default()).unwrap_err();
    assert_eq!(e.kind, K::TooLong);
}
