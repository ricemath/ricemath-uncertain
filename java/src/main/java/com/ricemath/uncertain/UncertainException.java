package com.ricemath.uncertain;

/** The one exception of the library. It names the error kind and the call that failed. */
public final class UncertainException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The kind of the error. */
    private final ErrorKind kind;
    /** The name of the C function that failed. */
    private final String function;
    /** The text that the C library gives for the status. */
    private final String statusName;
    /** The byte position of a parse error, or -1. */
    private int position = -1;

    /**
     * Makes an exception for a parse error.
     *
     * @param function the name of the C function that failed
     * @param position the byte position in the text
     */
    UncertainException(String function, int position) {
        this(ErrorKind.PARSE_ERROR, function, "parse_error");
        this.position = position;
    }

    /**
     * Returns the byte position of a parse error.
     *
     * @return the position in UTF-8 bytes; -1 when the error is not a parse error
     */
    public int position() {
        return position;
    }

    /**
     * Makes an exception.
     *
     * @param kind the kind of the error
     * @param function the name of the C function that failed
     * @param statusName the status text of the C library
     */
    UncertainException(ErrorKind kind, String function, String statusName) {
        super(kind + " in " + function + " (" + statusName + ")");
        this.kind = kind;
        this.function = function;
        this.statusName = statusName;
    }

    /**
     * Makes an exception with a cause.
     *
     * @param kind the kind of the error
     * @param function the name of the C function that failed
     * @param message the text for the reader
     * @param cause the cause, or null
     */
    UncertainException(ErrorKind kind, String function, String message, Throwable cause) {
        super(message, cause);
        this.kind = kind;
        this.function = function;
        this.statusName = kind.name().toLowerCase(java.util.Locale.ROOT);
    }

    /**
     * Returns the kind of the error.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the name of the C function that failed.
     *
     * @return the function name
     */
    public String function() {
        return function;
    }

    /**
     * Returns the status text of the C library.
     *
     * @return the status text
     */
    public String statusName() {
        return statusName;
    }
}
