# Methods of src/format.rs

## write_uncertain

Definition of the text form of a value `v` with standard uncertainty `u >= 0`. Steps of the code:

1. `u < 0` gives `FormatError::NegativeUncertainty`. NaN and infinity are written as text.
2. `u = 0`: write the shortest decimal text of `v` that reads back to the same float, then `+/-0`. Negative zero keeps its sign.
3. Otherwise round `u` to `options.digits` significant digits (half to even, on the exact decimal value of the float), and round `v` to the same decimal place.
4. Write the result in the style of `options` (plain, parenthesis, exponent, LaTeX forms).

It works in `no_std` and allocates nothing; a writer failure gives `FormatError::Write`. The rule is a definition of this library, tested against the reading side (`parse_uncertain`).

## parse_uncertain

Definition of the reading side. Reads every form that `write_uncertain` writes and some more: `1.234+/-0.056`, `1.234 ± 0.056`, `1.234(56)`, `(1.234+/-0.056)e+05`, `(1.234 \pm 0.056) \times 10^{5}`, `1.234 ± 4.5 %`, `nan+/-0.5`, `1.234 +- 0.056`, `1.234(56)e5`, `1.234(5.6)`, `1.234e5 +/- 5.6e3`. In `1.234(56)` the digits in the parentheses are at the last place of the value; with a decimal point they are an absolute number. A percent uncertainty is `|value| * p / 100` in `f64`. A plain number has uncertainty 0, or 1 at its last written digit with `options.implied_last_digit`. Decimal text is read exactly (correct rounding to the nearest float); numbers over 1300 bytes are an error. Errors carry the byte position (`ParseError`).
