//! Text forms and weighted mean through the C boundary: replay of `tests/fixtures/format.json`
//! (exact text) and `tests/fixtures/combine.json` (tolerance of the fixture header), the two-call
//! buffer rule, and one invalid input for each function.
use ricemath_uncertain_capi::*;
use serde_json::Value;

/// One C call per `unsafe` block.
macro_rules! c {
    ($e:expr) => {
        // SAFETY: each call site passes live arrays or handles of the stated length, writable outputs, or null as the test intends.
        unsafe { $e }
    };
}

type Outcome<T> = Result<T, Box<dyn core::error::Error + Send + Sync>>;

fn read(name: &str) -> Outcome<String> {
    let path = format!("{}/../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    Ok(std::fs::read_to_string(path)?)
}

fn code(case: &Value, key: &str, names: &[&str]) -> Outcome<i32> {
    let s = case[key].as_str().ok_or(key.to_owned())?;
    Ok(i32::try_from(
        names.iter().position(|n| *n == s).ok_or(s.to_owned())?,
    )?)
}

fn format_text(v: f64, u: f64, o: &RmUncertainFormatOptions, cap: usize) -> (i32, usize, Vec<u8>) {
    let mut buf = vec![0xAA_u8; cap];
    let mut needed = 0;
    // SAFETY: options and needed are valid; buf has cap bytes.
    let status = {
        c!(rm_uncertain_format(
            v,
            u,
            o,
            buf.as_mut_ptr(),
            cap,
            &raw mut needed
        ))
    };
    (status, needed, buf)
}

#[test]
fn format_replays_every_case_in_two_calls() -> Outcome<()> {
    let text = read("format.json")?;
    let mut count = 0;
    for line in text.lines().skip(1) {
        let case: Value = serde_json::from_str(line)?;
        let (v, u) = (
            case["v"].as_f64().ok_or("v")?,
            case["u"].as_f64().ok_or("u")?,
        );
        let o = RmUncertainFormatOptions {
            digits: i32::try_from(case["digits"].as_u64().ok_or("digits")?)?,
            style: code(
                &case,
                "style",
                &[
                    "PlusMinus",
                    "PlusMinusSign",
                    "Parenthesis",
                    "Latex",
                    "Percent",
                ],
            )?,
            exponent: code(
                &case,
                "exponent",
                &["Auto", "Never", "Always", "Engineering"],
            )?,
            always_sign: i32::from(case["always_sign"].as_bool().ok_or("sign")?),
        };
        let want = case["text"].as_str().ok_or("text")?;
        let (status, needed, _) = format_text(v, u, &o, 0);
        assert_eq!((status, needed), (0, want.len()), "{line}");
        let (status, again, buf) = format_text(v, u, &o, needed + 1);
        assert_eq!((status, again), (0, needed));
        assert_eq!(&buf[..needed], want.as_bytes(), "{line}");
        assert_eq!(buf[needed], 0);
        // A buffer that is too small stays unchanged.
        if needed > 0 {
            let (_, _, small) = format_text(v, u, &o, needed);
            assert!(small.iter().all(|b| *b == 0xAA));
        }
        count += 1;
    }
    assert!(count >= 700);
    Ok(())
}

fn parse(text: &str) -> (i32, f64, f64, i32, usize) {
    let (mut v, mut u, mut kind, mut pos) = (0.0, 0.0, -1, 0);
    // SAFETY: the text is readable for its length; outputs are writable.
    let status = {
        c!(rm_uncertain_parse(
            text.as_ptr(),
            text.len(),
            0,
            &raw mut v,
            &raw mut u,
            &raw mut kind,
            &raw mut pos,
        ))
    };
    (status, v, u, kind, pos)
}

#[test]
fn parse_reads_the_text_of_the_fixture_and_reports_an_error_position() -> Outcome<()> {
    let text = read("format.json")?;
    let mut checked = 0;
    for line in text.lines().skip(1) {
        let case: Value = serde_json::from_str(line)?;
        if case["style"] == "Percent" {
            continue;
        }
        let want_v: f64 = case["rv"].as_str().ok_or("rv")?.parse()?;
        let want_u: f64 = case["ru"].as_str().ok_or("ru")?.parse()?;
        let (status, v, u, _, _) = parse(case["text"].as_str().ok_or("text")?);
        assert_eq!(status, 0, "{line}");
        assert_eq!(
            (v.to_bits(), u.to_bits()),
            (want_v.to_bits(), want_u.to_bits()),
            "{line}"
        );
        checked += 1;
    }
    assert!(checked > 500);
    // One invalid input: the error kind and the byte position.
    let (status, v, _, kind, pos) = parse("1.2(3");
    assert_eq!((status, kind, pos, v), (21, 4, 5, 0.0));
    assert_eq!(parse("").0, 21);
    assert_eq!(parse("1.0 x").3, 7);
    Ok(())
}

#[test]
fn format_rejects_bad_input_and_null() {
    let ok = RmUncertainFormatOptions {
        digits: 2,
        style: 0,
        exponent: 0,
        always_sign: 0,
    };
    assert_eq!(format_text(1.0, -1.0, &ok, 8).0, 19);
    let bad = RmUncertainFormatOptions { digits: 4, ..ok };
    assert_eq!(format_text(1.0, 1.0, &bad, 8).0, 27);
    let mut needed = 0;
    // SAFETY: null options are checked by the function.
    let status = {
        c!(rm_uncertain_format(
            1.0,
            1.0,
            core::ptr::null(),
            core::ptr::null_mut(),
            0,
            &raw mut needed,
        ))
    };
    assert_eq!(status, 5);
    let mut buf = [0_u8; 32];
    let mut needed = 0;
    // SAFETY: valid pointers.
    let status = {
        c!(rm_uncertain_format_f32(
            0.2,
            0.01,
            &raw const ok,
            buf.as_mut_ptr(),
            32,
            &raw mut needed,
        ))
    };
    assert_eq!((status, &buf[..needed]), (0, b"0.200+/-0.010".as_slice()));
}

fn close(got: f64, want: f64, tol: f64) -> bool {
    if want == 0.0 {
        got.abs() <= tol
    } else {
        (got - want).abs() <= tol * want.abs()
    }
}

fn check_case(r: &RmUncertainCombineResult, case: &Value, tol: f64) -> Outcome<()> {
    let num =
        |c: &Value, k: &str| -> Outcome<f64> { Ok(c[k].as_str().ok_or(k.to_owned())?.parse()?) };
    let name = case["name"].as_str().ok_or("name")?;
    assert!(close(r.mean, num(case, "mean")?, tol), "{name} mean");
    assert!(
        close(r.u_internal, num(case, "u_internal")?, tol),
        "{name} u_internal"
    );
    assert!(close(r.chi2, num(case, "chi2")?, tol), "{name} chi2");
    assert!(
        close(r.birge_ratio, num(case, "birge_ratio")?, tol),
        "{name} birge"
    );
    assert!(
        close(r.u_external, num(case, "u_external")?, tol),
        "{name} u_external"
    );
    assert_eq!(r.dof as u64, case["dof"].as_u64().ok_or("dof")?);
    Ok(())
}

#[test]
fn weighted_mean_replays_every_case() -> Outcome<()> {
    let doc: Value = serde_json::from_str(&read("combine.json")?)?;
    let tol = doc["header"]["tolerance_rel"].as_f64().ok_or("tol")?;
    let nums = |c: &Value, k: &str| -> Outcome<Vec<f64>> {
        c[k].as_array()
            .ok_or(k.to_owned())?
            .iter()
            .map(|v| Ok(v.as_str().ok_or("s")?.parse()?))
            .collect()
    };
    let num =
        |c: &Value, k: &str| -> Outcome<f64> { Ok(c[k].as_str().ok_or(k.to_owned())?.parse()?) };
    let blank = RmUncertainCombineResult {
        mean: 0.0,
        u_internal: 0.0,
        chi2: 0.0,
        dof: 0,
        birge_ratio: 0.0,
        u_external: 0.0,
    };
    for case in doc["cases"].as_array().ok_or("cases")? {
        let x = nums(case, "x")?;
        let n = x.len();
        let mut r = blank;
        let mut s = blank;
        if case["kind"] == "plain" {
            let u = nums(case, "u")?;
            let mut w = vec![0.0; n];
            // SAFETY: arrays have n elements; outputs are writable.
            {
                assert_eq!(
                    c!(rm_uncertain_weighted_mean(
                        x.as_ptr(),
                        u.as_ptr(),
                        n,
                        &raw mut r
                    )),
                    0
                );
                assert_eq!(
                    c!(rm_uncertain_weighted_mean_scaled(
                        x.as_ptr(),
                        u.as_ptr(),
                        n,
                        &raw mut s
                    )),
                    0
                );
                assert_eq!(
                    c!(rm_uncertain_weights_of_mean(u.as_ptr(), n, w.as_mut_ptr())),
                    0
                );
            }
            assert!(close(s.u_external, num(case, "u_scaled")?, tol));
            for (g, h) in w.iter().zip(nums(case, "weights")?) {
                assert!(close(*g, h, tol));
            }
        } else {
            let cov = nums(case, "cov")?;
            let mut len = 0;
            // SAFETY: outputs are writable.
            assert_eq!(c!(rm_uncertain_combine_work_len(n, &raw mut len)), 0);
            let mut work = vec![0.0; len];
            // SAFETY: sizes as stated.
            let status = {
                c!(rm_uncertain_weighted_mean_correlated(
                    x.as_ptr(),
                    cov.as_ptr(),
                    n,
                    work.as_mut_ptr(),
                    len,
                    &raw mut r,
                ))
            };
            assert_eq!(status, 0);
        }
        check_case(&r, case, tol)?;
    }
    Ok(())
}

#[test]
fn combine_rejects_bad_input_and_keeps_outputs() {
    let mut r = RmUncertainCombineResult {
        mean: 7.0,
        u_internal: 0.0,
        chi2: 0.0,
        dof: 0,
        birge_ratio: 0.0,
        u_external: 0.0,
    };
    let (x, u) = ([1.0, 2.0], [1.0, 0.0]);
    // SAFETY: arrays have 2 elements; outputs are writable or null as tested.
    {
        assert_eq!(
            c!(rm_uncertain_weighted_mean(
                x.as_ptr(),
                u.as_ptr(),
                2,
                &raw mut r
            )),
            24
        );
        assert_eq!(
            c!(rm_uncertain_weighted_mean(
                x.as_ptr(),
                u.as_ptr(),
                0,
                &raw mut r
            )),
            22
        );
        assert_eq!(
            c!(rm_uncertain_weighted_mean(
                core::ptr::null(),
                u.as_ptr(),
                2,
                &raw mut r
            )),
            5
        );
        let mut work = [0.0; 3];
        let cov = [1.0, 0.0, 0.0, 1.0];
        assert_eq!(
            c!(rm_uncertain_weighted_mean_correlated(
                x.as_ptr(),
                cov.as_ptr(),
                2,
                work.as_mut_ptr(),
                3,
                &raw mut r
            )),
            26
        );
        let mut yes = -1;
        assert_eq!(
            c!(rm_uncertain_agrees_within(
                1.0,
                1.0,
                2.0,
                1.0,
                0.0,
                1.0,
                &raw mut yes
            )),
            0
        );
        assert_eq!(yes, 1);
        assert_eq!(
            c!(rm_uncertain_agrees_within(
                1.0,
                1.0,
                2.0,
                1.0,
                2.0,
                1.0,
                &raw mut yes
            )),
            24
        );
    }
    assert!((r.mean - 7.0).abs() < f64::EPSILON);
}

#[test]
fn weighted_mean_of_handles() {
    let (mut a, mut b, mut out) = (
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    // SAFETY: handles are created, used and freed once.
    {
        assert_eq!(c!(rm_uncertain_new(10.0, 1.0, &raw mut a)), 0);
        assert_eq!(c!(rm_uncertain_new(12.0, 2.0, &raw mut b)), 0);
        let list = [a.cast_const(), b.cast_const()];
        assert_eq!(
            c!(rm_uncertain_weighted_mean_of(
                list.as_ptr(),
                2,
                &raw mut out,
                core::ptr::null_mut()
            )),
            0
        );
        let mut m = 0.0;
        assert_eq!(c!(rm_uncertain_nominal(out, &raw mut m)), 0);
        assert!((m - 10.4).abs() < 1e-13);
        assert_eq!(
            c!(rm_uncertain_weighted_mean_of(
                list.as_ptr(),
                0,
                &raw mut out,
                core::ptr::null_mut()
            )),
            22
        );
        c!(rm_uncertain_free(out));
        c!(rm_uncertain_free(a));
        c!(rm_uncertain_free(b));
    }
}
