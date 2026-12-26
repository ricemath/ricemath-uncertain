package com.ricemath.uncertain;

/** The kind of a ratio interval. */
public enum RatioKind {
    /** Every ratio r with low &lt;= r &lt;= high. */
    BOUNDED,
    /** Every ratio r &lt;= low or r &gt;= high; the denominator may be 0. This is not a range. */
    OUTSIDE,
    /** Every ratio r &lt;= high; there is no low limit. */
    AT_MOST,
    /** Every ratio r &gt;= low; there is no high limit. */
    AT_LEAST,
    /** Every ratio; there is no limit. */
    UNLIMITED
}
