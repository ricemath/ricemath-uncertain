package com.ricemath.uncertain;

import java.util.OptionalDouble;

/**
 * The ratio interval of a quotient. A limit that does not exist is an empty {@link OptionalDouble}.
 *
 * @param kind the kind; for {@link RatioKind#OUTSIDE} the interval is not a range
 * @param low the low limit, empty when it does not exist
 * @param high the high limit, empty when it does not exist
 */
public record RatioInterval(RatioKind kind, OptionalDouble low, OptionalDouble high) {}
