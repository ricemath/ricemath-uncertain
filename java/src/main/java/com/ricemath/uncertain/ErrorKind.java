package com.ricemath.uncertain;

/** The kind of an error that the library reports. */
public enum ErrorKind {
    /** The standard deviation is negative or NaN. */
    INVALID_STD_DEV(1),
    /** Two inputs have sizes that do not fit together. */
    DIMENSION_MISMATCH(2),
    /** The covariance matrix has a value that is not finite. */
    NON_FINITE_COVARIANCE(3),
    /** The covariance matrix is not symmetric. */
    NOT_SYMMETRIC(4),
    /** A required input was null. */
    NULL_POINTER(5),
    /** The library stopped inside a call. */
    PANIC(6),
    /** The library reported a status that has no other name. */
    UNKNOWN_ERROR(7),
    /** The covariance matrix is not positive semidefinite. */
    NOT_POSITIVE_SEMIDEFINITE(8),
    /** All input identities are used. */
    VAR_ID_EXHAUSTED(9),
    /** The value is not exactly one independent input. */
    NOT_AN_INPUT(10),
    /** The C library could not be loaded. */
    LIBRARY_NOT_LOADED(-1);

    private final int status;

    ErrorKind(int status) {
        this.status = status;
    }

    /**
     * Finds the kind of a status of the C library.
     *
     * @param status a status other than 0
     * @return the kind; {@link #UNKNOWN_ERROR} when the status has no kind
     */
    static ErrorKind fromStatus(int status) {
        for (ErrorKind kind : values()) {
            if (kind.status == status) {
                return kind;
            }
        }
        return UNKNOWN_ERROR;
    }
}
