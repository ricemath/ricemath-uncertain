//! A value with its uncertainty as text: `1.234+/-0.056`, `1.234(56)`, LaTeX, and back.
//!
//! The writer takes the exact decimal value of each float (no rounding error from a binary
//! to decimal step), rounds the uncertainty to 1, 2 or 3 significant digits (half to even) and
//! rounds the value to the same decimal place. It works in `no_std` and allocates nothing: the
//! digits of a float stay in a fixed array on the stack. The rules are in
//! `docs/expansion/format-and-parse-rs.md`.

#[cfg(feature = "alloc")]
use alloc::string::String;
use core::fmt::{self, Write};

/// Digits of the exact decimal value of a float: at most 767 are needed; 800 are held.
const CAP: usize = 800;
/// Size of the work buffer that the parser uses to give a number to the float reader.
const BUF: usize = 1400;
/// Auto style: use an exponent when the decimal exponent is below this value.
const AUTO_LOW: i32 = -5;
/// Auto style: use an exponent when the decimal exponent is above this value.
const AUTO_HIGH: i32 = 15;

/// Significant digits of the uncertainty.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Digits {
    /// One digit.
    One,
    /// Two digits (the default).
    #[default]
    Two,
    /// Three digits.
    Three,
}

impl Digits {
    const fn count(self) -> usize {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
        }
    }
}

/// How the value and the uncertainty are joined.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    /// `1.234+/-0.056` (the default).
    #[default]
    PlusMinus,
    /// `1.234 ± 0.056`.
    PlusMinusSign,
    /// `1.234(56)`; with an uncertainty that has digits left of the decimal point, `12.3(1.5)`.
    Parenthesis,
    /// `1.234 \pm 0.056`.
    Latex,
    /// `1.234 ± 4.5 %`: the relative uncertainty to 2 significant digits.
    Percent,
}

/// When the common power of ten is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Exponent {
    /// An exponent when the decimal exponent of the larger of |value| and uncertainty
    /// (after rounding) is below -5 or above 15 (the default).
    #[default]
    Auto,
    /// Never an exponent: all digits are written.
    Never,
    /// Always an exponent equal to the decimal exponent of the larger number.
    Always,
    /// Always an exponent that is a multiple of 3 (not above the decimal exponent).
    Engineering,
}

/// Options of `write_uncertain`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FormatOptions {
    /// Significant digits of the uncertainty.
    pub digits: Digits,
    /// The joining style.
    pub style: Style,
    /// The exponent rule.
    pub exponent: Exponent,
    /// Write a plus sign for values of 0 or more.
    pub always_sign: bool,
}

/// Options of `parse_uncertain`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ParseOptions {
    /// A plain number such as `1.234` has the uncertainty 1 at its last written digit
    /// (0.001) instead of 0. The exponent counts: `1.5e3` gives 100.
    pub implied_last_digit: bool,
}

/// Error of `write_uncertain`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatError {
    /// The uncertainty is negative.
    NegativeUncertainty,
    /// The digits do not fit the work array (not reachable for finite `f64`).
    TooWide,
    /// The writer returned an error.
    Write,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NegativeUncertainty => "the uncertainty is negative",
            Self::TooWide => "the number has too many digits",
            Self::Write => "the writer failed",
        })
    }
}

impl core::error::Error for FormatError {}

impl From<fmt::Error> for FormatError {
    fn from(_: fmt::Error) -> Self {
        Self::Write
    }
}

/// Kind of a `ParseError`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseErrorKind {
    /// No text (only spaces or nothing).
    Empty,
    /// A number has no digit.
    NoDigits,
    /// A number has two decimal points.
    TwoDecimalPoints,
    /// An exponent has no digit.
    BadExponent,
    /// A `(` has no `)`.
    MissingCloseParen,
    /// The uncertainty is negative.
    NegativeUncertainty,
    /// A character that the grammar does not allow here.
    UnexpectedChar,
    /// Text after the end of the value.
    TrailingText,
    /// A number has more than 1300 bytes.
    TooLong,
    /// The pair does not make an `Uncertain` (for example a NaN uncertainty).
    InvalidUncertainty,
}

/// Error of `parse_uncertain`; `pos` is a byte position in the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseError {
    /// What is wrong.
    pub kind: ParseErrorKind,
    /// Byte position in the text.
    pub pos: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self.kind {
            ParseErrorKind::Empty => "empty text",
            ParseErrorKind::NoDigits => "a number has no digit",
            ParseErrorKind::TwoDecimalPoints => "two decimal points",
            ParseErrorKind::BadExponent => "an exponent has no digit",
            ParseErrorKind::MissingCloseParen => "missing closing parenthesis",
            ParseErrorKind::NegativeUncertainty => "negative uncertainty",
            ParseErrorKind::UnexpectedChar => "unexpected character",
            ParseErrorKind::TrailingText => "text after the end",
            ParseErrorKind::TooLong => "number too long",
            ParseErrorKind::InvalidUncertainty => "not a valid uncertain value",
        };
        write!(f, "{what} at byte {}", self.pos)
    }
}

impl core::error::Error for ParseError {}

// ---------------------------------------------------------------------------------------------
// Exact decimal digits of a float
// ---------------------------------------------------------------------------------------------

/// A non-negative integer `D` times `10^e`; `d` holds the digits of `D`, least significant first.
#[derive(Clone)]
struct Dec {
    d: [u8; CAP],
    len: usize,
    e: i32,
}

fn us(x: i32) -> usize {
    usize::try_from(x).unwrap_or(0)
}

fn to_i32(x: usize) -> i32 {
    i32::try_from(x).unwrap_or(i32::MAX)
}

impl Dec {
    const fn zero() -> Self {
        Self {
            d: [0; CAP],
            len: 1,
            e: 0,
        }
    }

    /// Digit `i` (0 when out of the array).
    fn dg(&self, i: usize) -> u8 {
        self.d.get(i).copied().unwrap_or(0)
    }

    /// Set digit `i` (nothing when out of the array).
    fn set(&mut self, i: usize, v: u8) {
        if let Some(c) = self.d.get_mut(i) {
            *c = v;
        }
    }

    fn is_zero(&self) -> bool {
        self.len == 1 && self.dg(0) == 0
    }

    fn trim(&mut self) {
        while self.len > 1 && self.dg(self.len - 1) == 0 {
            self.len -= 1;
        }
    }

    /// Decimal exponent of the leading digit (`i32::MIN` for zero).
    fn top_exp(&self) -> i32 {
        if self.is_zero() {
            i32::MIN
        } else {
            to_i32(self.len - 1) + self.e
        }
    }

    fn mul_small(&mut self, f: u64) -> Option<()> {
        let mut carry = 0_u64;
        for i in 0..self.len {
            let t = u64::from(self.dg(i)) * f + carry;
            self.set(i, u8::try_from(t % 10).unwrap_or(0));
            carry = t / 10;
        }
        while carry > 0 {
            if self.len == CAP {
                return None;
            }
            self.set(self.len, u8::try_from(carry % 10).unwrap_or(0));
            self.len += 1;
            carry /= 10;
        }
        Some(())
    }

    /// The exact value of a finite, non-negative float.
    fn from_f64(x: f64) -> Option<Self> {
        let bits = x.to_bits();
        let field = (bits >> 52) & 0x7ff;
        let frac = bits & ((1_u64 << 52) - 1);
        let (mut m, ex) = if field == 0 {
            (frac, -1074_i32)
        } else {
            (
                frac | (1_u64 << 52),
                i32::try_from(field).unwrap_or(0) - 1075,
            )
        };
        let mut out = Self::zero();
        if m == 0 {
            return Some(out);
        }
        out.len = 0;
        while m > 0 {
            out.set(out.len, u8::try_from(m % 10).unwrap_or(0));
            out.len += 1;
            m /= 10;
        }
        if ex >= 0 {
            let mut n = ex;
            while n > 0 {
                let k = n.min(20);
                out.mul_small(1_u64 << k)?;
                n -= k;
            }
        } else {
            let mut n = -ex;
            while n > 0 {
                let k = n.min(19);
                out.mul_small(5_u64.pow(u32::try_from(k).unwrap_or(0)))?;
                n -= k;
            }
            out.e = ex;
        }
        out.trim();
        Some(out)
    }

    fn get(&self, i: usize) -> u8 {
        if i < self.len { self.dg(i) } else { 0 }
    }

    fn increment(&mut self) -> Option<()> {
        let mut i = 0;
        loop {
            if i == self.len {
                if self.len == CAP {
                    return None;
                }
                self.set(self.len, 1);
                self.len += 1;
                return Some(());
            }
            let v = self.dg(i);
            if v == 9 {
                self.set(i, 0);
                i += 1;
            } else {
                self.set(i, v + 1);
                return Some(());
            }
        }
    }

    /// The value rounded to a multiple of `10^p` (half to even), as an integer at place `p`.
    fn round_to(&self, p: i32) -> Option<Self> {
        let mut out = Self::zero();
        out.e = p;
        if self.is_zero() {
            return Some(out);
        }
        if p <= self.e {
            let shift = us(self.e - p);
            if shift + self.len > CAP {
                return None;
            }
            for i in 0..self.len {
                out.set(shift + i, self.dg(i));
            }
            out.len = shift + self.len;
            return Some(out);
        }
        let k = us(p - self.e);
        let first = self.get(k - 1);
        let rest = (0..k - 1).take(self.len).any(|i| self.dg(i) != 0);
        let kept = self.get(k);
        if k < self.len {
            let n = self.len - k;
            for i in 0..n {
                out.set(i, self.dg(k + i));
            }
            out.len = n;
        }
        if first > 5 || (first == 5 && (rest || kept % 2 == 1)) {
            out.increment()?;
        }
        out.trim();
        Some(out)
    }

    /// Round to `n` significant digits; a carry keeps `n` digits.
    fn round_sig(&self, n: usize) -> Option<Self> {
        let p = self.top_exp() - to_i32(n - 1);
        let mut r = self.round_to(p)?;
        if r.len > n {
            r = Self::zero();
            r.len = n;
            r.set(n - 1, 1);
            r.e = p + 1;
        }
        Some(r)
    }
}

/// Write the digits of `r` (an integer at decimal place `place`) as a fixed-point number.
fn write_fixed(w: &mut impl Write, r: &Dec, place: i32) -> fmt::Result {
    let digit = |i: usize| char::from(b'0' + r.dg(r.len - 1 - i));
    if place >= 0 {
        for i in 0..r.len {
            w.write_char(digit(i))?;
        }
        if !r.is_zero() {
            for _ in 0..place {
                w.write_char('0')?;
            }
        }
        return Ok(());
    }
    let f = us(-place);
    if r.len > f {
        let int = r.len - f;
        for i in 0..int {
            w.write_char(digit(i))?;
        }
        w.write_char('.')?;
        for i in int..r.len {
            w.write_char(digit(i))?;
        }
    } else {
        w.write_str("0.")?;
        for _ in 0..f - r.len {
            w.write_char('0')?;
        }
        for i in 0..r.len {
            w.write_char(digit(i))?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Writer
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Prec {
    F64,
    F32,
}

const fn separator(style: Style) -> &'static str {
    match style {
        Style::PlusMinus | Style::Parenthesis => "+/-",
        Style::PlusMinusSign | Style::Percent => " ± ",
        Style::Latex => " \\pm ",
    }
}

fn write_special(w: &mut impl Write, x: f64, always_sign: bool) -> fmt::Result {
    if x.is_nan() {
        w.write_str("nan")
    } else if x.is_sign_negative() {
        w.write_str("-inf")
    } else if always_sign {
        w.write_str("+inf")
    } else {
        w.write_str("inf")
    }
}

/// The shortest text of the value that reads back to the same float.
fn write_shortest(
    w: &mut impl Write,
    v: f64,
    prec: Prec,
    sci: bool,
    always_sign: bool,
) -> fmt::Result {
    if !v.is_finite() {
        return write_special(w, v, always_sign);
    }
    if always_sign && !v.is_sign_negative() {
        w.write_char('+')?;
    }
    match (prec, sci) {
        (Prec::F64, false) => write!(w, "{v}"),
        (Prec::F64, true) => write!(w, "{v:e}"),
        // Rounding to f32 is exact here: the caller widened an f32.
        (Prec::F32, false) => write!(w, "{}", crate::math::k::<f32>(v)),
        (Prec::F32, true) => write!(w, "{:e}", crate::math::k::<f32>(v)),
    }
}

fn write_exp_suffix(w: &mut impl Write, style: Style, e: i32) -> fmt::Result {
    if style == Style::Latex {
        write!(w, " \\times 10^{{{e}}}")
    } else {
        write!(
            w,
            "e{}{:02}",
            if e < 0 { '-' } else { '+' },
            e.unsigned_abs()
        )
    }
}

fn write_nonfinite(
    w: &mut impl Write,
    (value, u): (f64, f64),
    o: FormatOptions,
    prec: Prec,
) -> Result<(), FormatError> {
    let sep = separator(o.style);
    write_shortest(w, value, prec, false, o.always_sign)?;
    w.write_str(sep)?;
    if !u.is_finite() {
        write_special(w, u, false)?;
    } else if u == 0.0 {
        w.write_char('0')?;
    } else {
        let ud = Dec::from_f64(u).ok_or(FormatError::TooWide)?;
        let r = ud.round_sig(o.digits.count()).ok_or(FormatError::TooWide)?;
        write_fixed(w, &r, r.e)?;
    }
    Ok(())
}

fn write_zero_uncertainty(
    w: &mut impl Write,
    value: f64,
    vdec: &Dec,
    o: FormatOptions,
    prec: Prec,
) -> Result<(), FormatError> {
    let top = vdec.top_exp();
    let sci = match o.exponent {
        Exponent::Never => false,
        Exponent::Always => !vdec.is_zero(),
        Exponent::Auto | Exponent::Engineering => {
            !vdec.is_zero() && !(AUTO_LOW..=AUTO_HIGH).contains(&top)
        }
    };
    write_shortest(w, value, prec, sci, o.always_sign)?;
    w.write_str(match o.style {
        Style::PlusMinus => "+/-0",
        Style::PlusMinusSign => " ± 0",
        Style::Latex => " \\pm 0",
        Style::Parenthesis => "(0)",
        Style::Percent => " ± 0 %",
    })?;
    Ok(())
}

fn write_percent(w: &mut impl Write, u: f64, value: f64) -> Result<(), FormatError> {
    let rel = u / value.abs() * 100.0;
    if rel.is_finite() {
        let rd = Dec::from_f64(rel).ok_or(FormatError::TooWide)?;
        let rr = rd.round_sig(2).ok_or(FormatError::TooWide)?;
        write_fixed(w, &rr, rr.e)?;
    } else {
        w.write_str("inf")?;
    }
    w.write_str(" %")?;
    Ok(())
}

fn write_impl(
    w: &mut impl Write,
    value: f64,
    u: f64,
    o: FormatOptions,
    prec: Prec,
) -> Result<(), FormatError> {
    if u < 0.0 {
        return Err(FormatError::NegativeUncertainty);
    }
    let sep = separator(o.style);
    let vdec = if value.is_finite() {
        Some(Dec::from_f64(value.abs()).ok_or(FormatError::TooWide)?)
    } else {
        None
    };
    // Non-finite value or uncertainty: value text, separator, uncertainty text.
    if vdec.is_none() || !u.is_finite() {
        return write_nonfinite(w, (value, u), o, prec);
    }
    let vdec = vdec.unwrap_or_else(Dec::zero);
    if u == 0.0 {
        return write_zero_uncertainty(w, value, &vdec, o, prec);
    }
    let ud = Dec::from_f64(u).ok_or(FormatError::TooWide)?;
    let r = ud.round_sig(o.digits.count()).ok_or(FormatError::TooWide)?;
    let v = vdec.round_to(r.e).ok_or(FormatError::TooWide)?;
    let m = v.top_exp().max(r.top_exp());
    let exp = match o.exponent {
        Exponent::Never => None,
        Exponent::Always => Some(m),
        Exponent::Auto => (!(AUTO_LOW..=AUTO_HIGH).contains(&m)).then_some(m),
        Exponent::Engineering => Some(m.div_euclid(3) * 3),
    };
    let place = r.e - exp.unwrap_or(0);
    let group = exp.is_some()
        && matches!(
            o.style,
            Style::PlusMinus | Style::PlusMinusSign | Style::Latex
        );
    if group {
        w.write_char('(')?;
    }
    if value.is_sign_negative() {
        w.write_char('-')?;
    } else if o.always_sign {
        w.write_char('+')?;
    }
    write_fixed(w, &v, place)?;
    match o.style {
        Style::Parenthesis => {
            w.write_char('(')?;
            if place < 0 && r.len <= us(-place) {
                for i in (0..r.len).rev() {
                    w.write_char(char::from(b'0' + r.dg(i)))?;
                }
            } else {
                write_fixed(w, &r, place)?;
            }
            w.write_char(')')?;
            if let Some(e) = exp {
                write_exp_suffix(w, o.style, e)?;
            }
        }
        Style::Percent => {
            if let Some(e) = exp {
                write_exp_suffix(w, o.style, e)?;
            }
            w.write_str(sep)?;
            write_percent(w, u, value)?;
        }
        _ => {
            w.write_str(sep)?;
            write_fixed(w, &r, place)?;
            if group {
                w.write_char(')')?;
            }
            if let Some(e) = exp {
                write_exp_suffix(w, o.style, e)?;
            }
        }
    }
    Ok(())
}

/// Write a value with its uncertainty as text.
///
/// # Usage
///
/// Units: none (the numbers keep the unit of the caller). `uncertainty` is a standard
/// uncertainty of 0 or more (NaN and infinity are written as text). The uncertainty is rounded
/// to `options.digits` significant digits (half to even, on the exact decimal value of the
/// float) and the value to the same decimal place. Works in `no_std`; allocates nothing.
/// Special cases: uncertainty 0 writes the shortest text of the value that reads back to the
/// same float and then `+/-0`; negative zero keeps its sign.
///
/// # Errors
///
/// `FormatError::NegativeUncertainty` when `uncertainty < 0`; `FormatError::Write` when the
/// writer fails.
///
/// # Examples
///
/// ```
/// use ricemath_uncertain::format::{FormatOptions, write_uncertain};
/// let mut s = String::new();
/// write_uncertain(&mut s, 0.2, 0.01, &FormatOptions::default()).unwrap();
/// assert_eq!(s, "0.200+/-0.010");
/// ```
///
/// # See also
///
/// `format_uncertain`, `parse_uncertain`.
///
/// # References
/// Method: `docs/methods/format.md#write_uncertain` (kind: definition).
/// - No outside source: the section gives the definition or the derivation.
pub fn write_uncertain(
    w: &mut impl Write,
    value: f64,
    uncertainty: f64,
    options: &FormatOptions,
) -> Result<(), FormatError> {
    write_impl(w, value, uncertainty, *options, Prec::F64)
}

/// Write an `f32` value with its uncertainty as text (the same rules; the value and the
/// uncertainty are widened to `f64` exactly).
///
/// # Usage
///
/// Same as `write_uncertain`; with uncertainty 0 the shortest text is that of the `f32`.
///
/// # Errors
///
/// `FormatError::NegativeUncertainty` when `uncertainty < 0`; `FormatError::Write` when the
/// writer fails.
///
/// # Examples
///
/// ```
/// use ricemath_uncertain::format::{FormatOptions, write_uncertain_f32};
/// let mut s = String::new();
/// write_uncertain_f32(&mut s, 3.1415, 0.0, &FormatOptions::default()).unwrap();
/// assert_eq!(s, "3.1415+/-0");
/// ```
///
/// # See also
///
/// `write_uncertain`.
///
/// # References
/// Same method and sources as [`write_uncertain`].
pub fn write_uncertain_f32(
    w: &mut impl Write,
    value: f32,
    uncertainty: f32,
    options: &FormatOptions,
) -> Result<(), FormatError> {
    write_impl(
        w,
        f64::from(value),
        f64::from(uncertainty),
        *options,
        Prec::F32,
    )
}

/// Format a value with its uncertainty as a `String` (needs feature `alloc`).
///
/// # Usage
///
/// Same as `write_uncertain`.
///
/// # Errors
///
/// `FormatError::NegativeUncertainty` when `uncertainty < 0`.
///
/// # Examples
///
/// ```
/// use ricemath_uncertain::format::{FormatOptions, Style, format_uncertain};
/// let o = FormatOptions { style: Style::Parenthesis, ..FormatOptions::default() };
/// assert_eq!(format_uncertain(1.234, 0.056, &o).unwrap(), "1.234(56)");
/// ```
///
/// # See also
///
/// `write_uncertain`.
///
/// # References
/// Same method and sources as [`write_uncertain`].
#[cfg(feature = "alloc")]
pub fn format_uncertain(
    value: f64,
    uncertainty: f64,
    options: &FormatOptions,
) -> Result<String, FormatError> {
    let mut s = String::new();
    write_uncertain(&mut s, value, uncertainty, options)?;
    Ok(s)
}

/// Format an `f32` value with its uncertainty as a `String` (needs feature `alloc`).
///
/// # Usage
///
/// Same as `write_uncertain_f32`.
///
/// # Errors
///
/// `FormatError::NegativeUncertainty` when `uncertainty < 0`.
///
/// # Examples
///
/// ```
/// use ricemath_uncertain::format::{FormatOptions, format_uncertain_f32};
/// assert_eq!(format_uncertain_f32(0.5, 0.25, &FormatOptions::default()).unwrap(), "0.50+/-0.25");
/// ```
///
/// # See also
///
/// `format_uncertain`.
///
/// # References
/// Same method and sources as [`write_uncertain_f32`].
#[cfg(feature = "alloc")]
pub fn format_uncertain_f32(
    value: f32,
    uncertainty: f32,
    options: &FormatOptions,
) -> Result<String, FormatError> {
    let mut s = String::new();
    write_uncertain_f32(&mut s, value, uncertainty, options)?;
    Ok(s)
}

#[cfg(feature = "alloc")]
impl fmt::Display for crate::Uncertain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_uncertain(f, self.nominal(), self.std_dev(), &FormatOptions::default())
            .map_err(|_| fmt::Error)
    }
}

#[cfg(feature = "alloc")]
impl core::str::FromStr for crate::Uncertain {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, ParseError> {
        let (v, u) = parse_uncertain(s, &ParseOptions::default())?;
        Self::new(v, u).map_err(|_| ParseError {
            kind: ParseErrorKind::InvalidUncertainty,
            pos: 0,
        })
    }
}

// ---------------------------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------------------------

struct Buf {
    b: [u8; BUF],
    n: usize,
}

impl Write for Buf {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.n + s.len();
        if end > BUF {
            return Err(fmt::Error);
        }
        self.b
            .get_mut(self.n..end)
            .ok_or(fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.n = end;
        Ok(())
    }
}

/// A scanned mantissa: sign, digit text (with the point), digits after the point.
#[derive(Clone, Copy)]
struct Mant {
    sign_pos: usize,
    neg: bool,
    a: usize,
    b: usize,
    frac: i64,
    special: Option<f64>,
}

struct Parser<'a> {
    s: &'a str,
    b: &'a [u8],
    i: usize,
}

type PResult<T> = Result<T, ParseError>;

const fn err<T>(kind: ParseErrorKind, pos: usize) -> PResult<T> {
    Err(ParseError { kind, pos })
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1;
        }
    }

    fn eat(&mut self, lit: &str) -> bool {
        if self
            .b
            .get(self.i..)
            .is_some_and(|t| t.starts_with(lit.as_bytes()))
        {
            self.i += lit.len();
            true
        } else {
            false
        }
    }

    fn eat_nocase(&mut self, lit: &str) -> bool {
        let n = lit.len();
        if self
            .b
            .get(self.i..self.i + n)
            .is_some_and(|t| t.eq_ignore_ascii_case(lit.as_bytes()))
        {
            self.i += n;
            true
        } else {
            false
        }
    }

    fn mantissa(&mut self) -> PResult<Mant> {
        let sign_pos = self.i;
        let mut neg = false;
        if self.eat("-") || self.eat("\u{2212}") {
            neg = true;
        } else {
            self.eat("+");
        }
        let a = self.i;
        let mut m = Mant {
            sign_pos,
            neg,
            a,
            b: a,
            frac: 0,
            special: None,
        };
        if self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
            if self.eat_nocase("nan") {
                m.special = Some(f64::NAN);
            } else if self.eat_nocase("infinity") || self.eat_nocase("inf") {
                m.special = Some(if neg {
                    f64::NEG_INFINITY
                } else {
                    f64::INFINITY
                });
            } else {
                return err(ParseErrorKind::UnexpectedChar, self.i);
            }
            m.b = self.i;
            return Ok(m);
        }
        let mut digits = 0;
        let mut point = false;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                digits += 1;
                if point {
                    m.frac += 1;
                }
            } else if c == b'.' {
                if point {
                    return err(ParseErrorKind::TwoDecimalPoints, self.i);
                }
                point = true;
            } else {
                break;
            }
            self.i += 1;
        }
        if digits == 0 {
            return err(ParseErrorKind::NoDigits, self.i);
        }
        m.b = self.i;
        Ok(m)
    }

    /// An exponent `e5`, `E-3`, `e+05`; none when the next byte is not `e`.
    fn exp_part(&mut self) -> PResult<Option<i64>> {
        if !matches!(self.peek(), Some(b'e' | b'E')) {
            return Ok(None);
        }
        let at = self.i;
        self.i += 1;
        self.int_part(at).map(Some)
    }

    /// A signed integer; error at `at` when it has no digit.
    fn int_part(&mut self, at: usize) -> PResult<i64> {
        let neg = if self.eat("-") || self.eat("\u{2212}") {
            true
        } else {
            self.eat("+");
            false
        };
        let mut n = 0_i64;
        let mut any = false;
        while let Some(c) = self.peek().filter(u8::is_ascii_digit) {
            n = (n * 10 + i64::from(c - b'0')).min(1_000_000);
            any = true;
            self.i += 1;
        }
        if !any {
            return err(ParseErrorKind::BadExponent, at);
        }
        Ok(if neg { -n } else { n })
    }

    /// `e5`, `× 10^5`, `\times 10^{5}`, `x10^5`, `*10^5` after a group or parenthesis.
    fn exp_suffix(&mut self) -> PResult<i64> {
        let save = self.i;
        self.ws();
        if let Some(e) = self.exp_part()? {
            return Ok(e);
        }
        if self.eat("\u{d7}") || self.eat("\\times") || self.eat("x") || self.eat("*") {
            self.ws();
            if self.eat("10") {
                self.ws();
                if self.eat("^") {
                    self.ws();
                    let braced = self.eat("{");
                    self.ws();
                    let at = self.i;
                    let e = self.int_part(at)?;
                    self.ws();
                    if braced && !self.eat("}") {
                        return err(ParseErrorKind::UnexpectedChar, self.i);
                    }
                    return Ok(e);
                }
            }
            return err(ParseErrorKind::UnexpectedChar, self.i);
        }
        self.i = save;
        Ok(0)
    }

    fn sep(&mut self) -> bool {
        self.eat("+/-") || self.eat("+-") || self.eat("\\pm") || self.eat("\u{b1}")
    }

    fn number(&self, m: &Mant, exp: i64, pos: usize) -> PResult<f64> {
        if let Some(x) = m.special {
            return Ok(x);
        }
        let mut buf = Buf { b: [0; BUF], n: 0 };
        let ok = write!(
            buf,
            "{}{}e{}",
            if m.neg { "-" } else { "" },
            &self.s[m.a..m.b],
            exp
        );
        if ok.is_err() {
            return err(ParseErrorKind::TooLong, pos);
        }
        let text = core::str::from_utf8(buf.b.get(..buf.n).unwrap_or(&[])).unwrap_or("0");
        text.parse::<f64>()
            .or_else(|_| err(ParseErrorKind::UnexpectedChar, pos))
    }

    fn unsigned_unc(&mut self) -> PResult<(Mant, i64)> {
        let m = self.mantissa()?;
        if m.neg {
            return err(ParseErrorKind::NegativeUncertainty, m.sign_pos);
        }
        let e = self.exp_part()?.unwrap_or(0);
        Ok((m, e))
    }

    fn finish(&mut self) -> PResult<()> {
        self.ws();
        if self.i < self.b.len() {
            return err(ParseErrorKind::TrailingText, self.i);
        }
        Ok(())
    }

    fn grouped(&mut self) -> PResult<(f64, f64)> {
        self.i += 1;
        self.ws();
        let vm = self.mantissa()?;
        let ve = self.exp_part()?.unwrap_or(0);
        self.ws();
        let at = self.i;
        if !self.sep() {
            return err(ParseErrorKind::UnexpectedChar, at);
        }
        self.ws();
        let (um, ue) = self.unsigned_unc()?;
        self.ws();
        if !self.eat(")") {
            return err(ParseErrorKind::MissingCloseParen, self.i);
        }
        let e = self.exp_suffix()?;
        self.finish()?;
        Ok((
            self.number(&vm, ve + e, vm.a)?,
            self.number(&um, ue + e, um.a)?,
        ))
    }

    fn plain(&mut self, o: ParseOptions) -> PResult<(f64, f64)> {
        let vm = self.mantissa()?;
        let own = self.exp_part()?;
        let ve = own.unwrap_or(0);
        self.ws();
        if own.is_none() && vm.special.is_none() && self.peek() == Some(b'(') {
            self.i += 1;
            self.ws();
            let um = self.mantissa()?;
            if um.neg {
                return err(ParseErrorKind::NegativeUncertainty, um.sign_pos);
            }
            self.ws();
            if !self.eat(")") {
                return err(ParseErrorKind::MissingCloseParen, self.i);
            }
            let e = self.exp_suffix()?;
            self.finish()?;
            let has_point = self.s[um.a..um.b].contains('.');
            let shift = if has_point { 0 } else { -vm.frac };
            return Ok((
                self.number(&vm, e, vm.a)?,
                self.number(&um, e + shift, um.a)?,
            ));
        }
        let value = self.number(&vm, ve, vm.a)?;
        let at = self.i;
        if self.sep() {
            self.ws();
            let (um, ue) = self.unsigned_unc()?;
            let mut u = self.number(&um, ue, um.a)?;
            let save = self.i;
            self.ws();
            if self.eat("%") {
                u = value.abs() * u / 100.0;
            } else {
                self.i = save;
            }
            self.finish()?;
            return Ok((value, u));
        }
        if self.i < self.b.len() {
            return err(ParseErrorKind::TrailingText, at.max(self.i));
        }
        let u = if o.implied_last_digit && vm.special.is_none() {
            let mut buf = Buf { b: [0; BUF], n: 0 };
            let _ = write!(buf, "1e{}", ve - vm.frac);
            core::str::from_utf8(buf.b.get(..buf.n).unwrap_or(&[]))
                .unwrap_or("0")
                .parse::<f64>()
                .unwrap_or(0.0)
        } else {
            0.0
        };
        Ok((value, u))
    }
}

/// Read a value with its uncertainty from text.
///
/// # Usage
///
/// Reads every form that `write_uncertain` writes (`1.234+/-0.056`, `1.234 ± 0.056`,
/// `1.234(56)`, `(1.234+/-0.056)e+05`, `(1.234 \pm 0.056) \times 10^{5}`, `1.234 ± 4.5 %`,
/// `nan+/-0.5`) and also `1.234 +- 0.056`, `1.234(56)e5`, `1.234(5.6)`, `(1.234 +/- 0.056)e5`,
/// `(1.234 ± 0.056) × 10^5`, `1.234e5 +/- 5.6e3`. Spaces around the signs are free. In
/// `1.234(56)` the digits in parentheses are at the last place of the value; with a decimal
/// point (`1.234(5.6)`) they are an absolute number. A percent uncertainty is `|value| * p / 100`
/// in `f64`. A plain number has uncertainty 0, or with `options.implied_last_digit` the
/// uncertainty 1 at its last written digit. The numbers are read exactly (correct rounding of
/// the decimal text to the nearest float). Numbers over 1300 bytes are an error.
///
/// # Errors
///
/// A `ParseError` with the byte position: empty text, a number without digits, two decimal
/// points, an exponent without digits, a missing `)`, a negative uncertainty, an unexpected
/// character, text after the end.
///
/// # Examples
///
/// ```
/// use ricemath_uncertain::format::{ParseOptions, parse_uncertain};
/// let (v, u) = parse_uncertain("1.234(56)", &ParseOptions::default()).unwrap();
/// assert_eq!((v, u), (1.234, 0.056));
/// ```
///
/// # See also
///
/// `write_uncertain`.
///
/// # References
/// Method: `docs/methods/format.md#parse_uncertain` (kind: definition).
/// - No outside source: the section gives the definition or the derivation.
pub fn parse_uncertain(text: &str, options: &ParseOptions) -> Result<(f64, f64), ParseError> {
    let mut p = Parser {
        s: text,
        b: text.as_bytes(),
        i: 0,
    };
    p.ws();
    if p.i >= p.b.len() {
        return err(ParseErrorKind::Empty, 0);
    }
    if p.peek() == Some(b'(') {
        p.grouped()
    } else {
        let r = p.plain(*options)?;
        Ok(r)
    }
}
