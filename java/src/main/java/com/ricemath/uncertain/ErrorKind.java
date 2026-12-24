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
    /** A fit has fewer points than parameters. */
    FIT_TOO_FEW_POINTS(11),
    /** A fit input is NaN or infinite. */
    FIT_NON_FINITE(12),
    /** A fit uncertainty is not above zero, or a correlation is outside (-1, 1). */
    FIT_INVALID_UNCERTAINTY(13),
    /** The fit has no unique solution, for example when all x are equal. */
    FIT_SINGULAR(14),
    /** The covariance matrix of the data is not positive definite. */
    FIT_NOT_POSITIVE_DEFINITE(15),
    /** The work buffer of a fit is too short. */
    FIT_WORK_TOO_SMALL(16),
    /** Scaling by the reduced chi squared needs one degree of freedom. */
    FIT_NO_DEGREES_OF_FREEDOM(17),
    /** The iteration of the York fit did not converge. */
    FIT_NO_CONVERGENCE(18),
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
