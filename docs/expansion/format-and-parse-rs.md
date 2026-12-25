# Uncertainty as text (Rust)

Module `format` (file `src/format.rs`), the names are not re-exported at the crate root (`ricemath_uncertain::format::...`). Task UNCERTAIN-FORMAT-AND-PARSE-RS. The crate has no `spec/` folder, so the rules are here and in the function docs.

## Signatures

```rust
pub enum Digits { One, Two /* default */, Three }
pub enum Style { PlusMinus /* default */, PlusMinusSign, Parenthesis, Latex, Percent }
pub enum Exponent { Auto /* default */, Never, Always, Engineering }
pub struct FormatOptions { pub digits: Digits, pub style: Style, pub exponent: Exponent, pub always_sign: bool }
pub struct ParseOptions { pub implied_last_digit: bool }
pub enum FormatError { NegativeUncertainty, TooWide, Write }
pub enum ParseErrorKind { Empty, NoDigits, TwoDecimalPoints, BadExponent, MissingCloseParen,
    NegativeUncertainty, UnexpectedChar, TrailingText, TooLong, InvalidUncertainty }
pub struct ParseError { pub kind: ParseErrorKind, pub pos: usize }   // pos: byte position
pub fn write_uncertain(w: &mut impl core::fmt::Write, value: f64, uncertainty: f64, o: &FormatOptions) -> Result<(), FormatError>
pub fn write_uncertain_f32(w: &mut impl core::fmt::Write, value: f32, uncertainty: f32, o: &FormatOptions) -> Result<(), FormatError>
pub fn format_uncertain(value: f64, uncertainty: f64, o: &FormatOptions) -> Result<String, FormatError>      // feature alloc
pub fn format_uncertain_f32(value: f32, uncertainty: f32, o: &FormatOptions) -> Result<String, FormatError> // feature alloc
pub fn parse_uncertain(text: &str, o: &ParseOptions) -> Result<(f64, f64), ParseError>
impl core::fmt::Display for Uncertain   // default options; Uncertain had no Display before
impl core::str::FromStr for Uncertain   // parse_uncertain with default options; Err = ParseError
```

## Rules

- The exact decimal value of each float is held in a fixed array of 800 digits (at most 767 are needed); nothing is allocated, the writer works in `no_std`. Rounding is half to even on the exact value (no double rounding).
- The uncertainty is rounded to `digits` significant digits. When the rounding carries (0.0996, 2 digits, gives 0.10) `digits` digits are kept. The value is rounded to the same decimal place. Both share one exponent.
- `Exponent::Auto` writes an exponent when the decimal exponent of the larger of the rounded value and the rounded uncertainty is under -5 or over 15. `Always` writes it always. `Engineering` writes it always, as a multiple of 3 not above that exponent. `Never` writes all digits.
- Styles: `1.234+/-0.056`; `1.234 ± 0.056`; `1.234(56)`; `1.234 \pm 0.056`; `1.234 ± 4.5 %`. With an exponent: `(1.234+/-0.056)e+05`, `1.234(56)e+05`, `(1.234 \pm 0.056) \times 10^{5}`. Parenthesis: the digits of the uncertainty without a point when it has no digit left of the point (`0.20(1)`); otherwise with the point (`12.3(1.5)`). Percent: the value as usual, then the relative uncertainty `u / |v| * 100` (in `f64`) to 2 significant digits; the exponent belongs to the value only.
- Uncertainty 0: the shortest text of the value that reads back to the same float (Rust `{}`; `{:e}` when an exponent applies), then `+/-0` (Parenthesis `(0)`). The `digits` option does not matter. Uncertainty NaN or infinite: `+/-nan`, `+/-inf` after the shortest text of the value. Value NaN or infinite: `nan+/-0.50`, `inf+/-0.50` (the uncertainty rounded as usual, no exponent; Parenthesis and Percent use their separator `+/-` or ` ± ` form). Negative zero keeps its sign. A negative uncertainty is `FormatError::NegativeUncertainty`.
- Parser: all forms of the writer, and `+-`, `1.234(56)e5`, `1.234(5.6)` (a point makes the number absolute), `1.234e5 +/- 5.6e3`, `(1.234 ± 0.056) × 10^5` (also `x`, `*`, `\times`), `nan`, `inf`. Spaces around the signs are free. Numbers are read by the float reader of the standard library after the digits and the exponent are put together (correct rounding). A number with an own exponent cannot be followed by `(...)`. Plain number: uncertainty 0; with `implied_last_digit` 1 at the last written digit, scaled by the exponent (`1.5e3` gives 100). Percent: `|v| * p / 100` in `f64` (not exact). A number over 1300 bytes is `TooLong`.

## Sources

- The examples of the documentation of the Python package `uncertainties` (https://uncertainties.readthedocs.io/en/latest/formatting.html, read 2026-12-24, `read: via` this task): only the five texts `0.200+/-0.010`, `0.20+/-0.01`, `(2.0+/-0.1)e-01`, `+0.20(1)`, `3.1415+/-0` are used, as test values. No code of the package was read.
- Rounding and the forms are written from the equations of the task text (derived). The rounding rule of the Particle Data Group was not read and `docs/sources/` holds no copy: `digits: Pdg` is left out; add it when the document is in `docs/sources/`.
- `docs/sverif/proposed/` holds `correlated_values_norm.yaml`, `correlation_matrix.yaml` and `std_score.yaml`: none names a job of this task, so no draft was moved. `docs/sverif/expansion.md` row S6 (`impl FromStr`, `impl Display`) is built here.

## Languages that have the functions now (task UNCERTAIN-FORMAT-AND-WEIGHTED-MEAN-C-BINDINGS)

- C library (`rm_uncertain_format`, `rm_uncertain_format_f32`, `rm_uncertain_parse`), C# (`Uncertain.Format`, `FormatF32`, `Parse`, `ToString(format)`), Java (`Uncertain.format`, `formatF32`, `parse`, `toString`), Python over ctypes (`format_uncertain`, `format_uncertain_f32`, `parse_uncertain`, method `Uncertain.format`).
- Go (task UNCERTAIN-FORMAT-AND-WEIGHTED-MEAN-NATIVE-PORTS): native port in `go/format.go` (`FormatUncertain`, `FormatUncertainF32`, `ParseUncertain`, `ParseUncertainValue`, `Uncertain.String`); it replays `tests/fixtures/format.json` and tests one invalid input.
- Not yet: Ada, WebAssembly and JavaScript and the Excel add-in (the next runs of the native-ports task), the compiled Python module (pyo3; it has no fit functions either), Perl (pure Perl, no C library, and the exact 800-digit writer is not ported), MATLAB and Octave, R, Fortran, COBOL and the Excel XLL (each of these layers lacks every newer C function; the next task wraps them with their generators). Each of their pages says so.
- Each language replays `tests/fixtures/format.json` and tests one invalid input (`1.2(3` gives a parse error at byte 5; a negative uncertainty gives a format error).

## Left out

- `_u` / `_propagate` versions: text output has no first-order rule.
- `parse_uncertain_f32`: reading to `f64` and casting rounds twice; a correct version needs its own float reader.
- `digits: Pdg`: see Sources.
- `capi/` and the other languages: the next tasks.

## Accuracy

`tools/oracle/gen_format.py` (Python `decimal`, exact value of each float, ROUND_HALF_EVEN, shares no code with the crate) writes `tests/fixtures/format.json`: 700 cases with values from 1e-300 to 1e300 (and 5e-324, 1.8e308), both signs, uncertainties larger than the value, carries at 0.95, 0.995, 9.96 and 0.0996, ties such as 0.125. `tests/format.rs` requires equal text for every case, and for every case except Percent that `parse_uncertain` of the text gives exactly the two rounded numbers (bit for bit). It also holds 61 parser texts and 20 invalid texts with their byte positions.
