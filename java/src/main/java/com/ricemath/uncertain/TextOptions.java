package com.ricemath.uncertain;

/**
 * The options of the text form of a value with uncertainty.
 *
 * @param digits the significant digits of the uncertainty: 1, 2 or 3
 * @param style 0 plus-minus, 1 plus-minus sign, 2 parenthesis, 3 LaTeX, 4 percent
 * @param exponent 0 auto, 1 never, 2 always, 3 engineering
 * @param alwaysSign true to write a plus sign for values of 0 or more
 */
public record TextOptions(int digits, int style, int exponent, boolean alwaysSign) {
    /** The default options: two digits, plus-minus, automatic exponent, no plus sign. */
    public static final TextOptions DEFAULT = new TextOptions(2, 0, 0, false);
}
