      *> Direct calls: relations between results, and the error statuses.
      *> No expected number is typed here: each result is compared with
      *> another result of the C library or with the value that was put in.
IDENTIFICATION DIVISION.
PROGRAM-ID. DIRECT.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSTATUS.
COPY RMTYPES.
01  H-X                          USAGE POINTER.
01  H-Y                          USAGE POINTER.
01  H-Z                          USAGE POINTER.
01  H-W                          USAGE POINTER.
01  H-NULL                       USAGE POINTER VALUE NULL.
01  H-SAVED                      USAGE POINTER.
01  NOM-X                        COMP-2 VALUE 10.0.
01  SD-X                         COMP-2 VALUE 0.5.
01  NOM-Y                        COMP-2 VALUE 3.0.
01  SD-Y                         COMP-2 VALUE 0.2.
01  BAD-SD                       COMP-2 VALUE -1.0.
01  ST                           BINARY-LONG.
01  D-1                          COMP-2.
01  D-2                          COMP-2.
01  D-3                          COMP-2.
01  A-VAL                        COMP-2.
01  B-VAL                        COMP-2.
01  LABEL-TEXT                   PIC X(40).
01  FAILS                        BINARY-LONG VALUE 0.
01  CHECKS                       BINARY-LONG VALUE 0.
01  WANT-STATUS                  BINARY-LONG.
01  NOMS                         COMP-2 OCCURS 2.
01  COV                          COMP-2 OCCURS 4.
01  GOT                          COMP-2 OCCURS 4.
01  HS                           USAGE POINTER OCCURS 2.
01  N-TWO                        BINARY-C-LONG UNSIGNED VALUE 2.
01  N-ZERO                       BINARY-C-LONG UNSIGNED VALUE 0.
01  SAMPLES                      BINARY-C-LONG UNSIGNED VALUE 10.
01  SEED                         BINARY-DOUBLE UNSIGNED VALUE 7.
01  WHOLE-OK                     BINARY-DOUBLE VALUE 9007199254740992.
01  WHOLE-BAD                    BINARY-DOUBLE VALUE 9007199254740993.
01  WHOLE-WANT                   COMP-2 VALUE 9007199254740992.0.
01  NO-FN                        USAGE PROGRAM-POINTER.
01  NAME-PTR                     USAGE POINTER.
01  NAME-TEXT                    PIC X(40).
LINKAGE SECTION.
01  NAME-VIEW                    PIC X(40).

PROCEDURE DIVISION.
MAIN-PARA.
    PERFORM T-VERSION-AND-NAMES
    PERFORM T-ARITHMETIC
    PERFORM T-CORRELATION
    PERFORM T-CORRELATED-VALUES
    PERFORM T-ERRORS
    DISPLAY CHECKS " checks, " FAILS " failures"
    MOVE 0 TO RETURN-CODE
    IF FAILS > 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

T-VERSION-AND-NAMES.
    CALL "rm_uncertain_version" RETURNING NAME-PTR
    MOVE "version text is not null" TO LABEL-TEXT
    IF NAME-PTR = NULL
        PERFORM FAILED
    ELSE
        PERFORM PASSED
    END-IF
    CALL "rm_uncertain_status_name" USING
        BY VALUE RM-UNCERTAIN-INVALID-STD-DEV RETURNING NAME-PTR
    SET ADDRESS OF NAME-VIEW TO NAME-PTR
    MOVE SPACES TO NAME-TEXT
    UNSTRING NAME-VIEW DELIMITED BY X"00" INTO NAME-TEXT
    END-UNSTRING
    MOVE "status 1 is named invalid_std_dev" TO LABEL-TEXT
    IF NAME-TEXT = "invalid_std_dev"
        PERFORM PASSED
    ELSE
        PERFORM FAILED
    END-IF.

T-ARITHMETIC.
    CALL "rm_uncertain_new" USING
        BY VALUE NOM-X BY VALUE SD-X BY REFERENCE H-X RETURNING ST
    MOVE RM-UNCERTAIN-OK TO WANT-STATUS
    MOVE "new x" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_new" USING
        BY VALUE NOM-Y BY VALUE SD-Y BY REFERENCE H-Y RETURNING ST
    MOVE "new y" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_nominal" USING
        BY VALUE H-X BY REFERENCE A-VAL RETURNING ST
    MOVE "nominal x" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE NOM-X TO B-VAL
    PERFORM CHECK-NEAR
    CALL "rm_uncertain_std_dev" USING
        BY VALUE H-X BY REFERENCE A-VAL RETURNING ST
    MOVE SD-X TO B-VAL
    MOVE "std_dev x is the value put in" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    CALL "rm_uncertain_variance" USING
        BY VALUE H-X BY REFERENCE A-VAL RETURNING ST
    COMPUTE B-VAL = SD-X * SD-X
    MOVE "variance x is std_dev squared" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    *> z = x * y: nominal is the product of the nominals.
    CALL "rm_uncertain_mul" USING
        BY VALUE H-X BY VALUE H-Y BY REFERENCE H-Z RETURNING ST
    MOVE "mul" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_nominal" USING
        BY VALUE H-Z BY REFERENCE A-VAL RETURNING ST
    COMPUTE B-VAL = NOM-X * NOM-Y
    MOVE "nominal of x * y" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    *> d(x * y) / dx is the nominal of y.
    CALL "rm_uncertain_derivative" USING
        BY VALUE H-Z BY VALUE H-X BY REFERENCE A-VAL RETURNING ST
    MOVE "derivative" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE NOM-Y TO B-VAL
    PERFORM CHECK-NEAR
    *> x - x has no uncertainty, because x is one input.
    CALL "rm_uncertain_sub" USING
        BY VALUE H-X BY VALUE H-X BY REFERENCE H-W RETURNING ST
    MOVE "sub" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_std_dev" USING
        BY VALUE H-W BY REFERENCE A-VAL RETURNING ST
    MOVE 0.0 TO B-VAL
    MOVE "std_dev of x - x is zero" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    CALL "rm_uncertain_free" USING BY VALUE H-W
    *> exact value, clone and negation.
    CALL "rm_uncertain_exact" USING
        BY VALUE NOM-Y BY REFERENCE H-W RETURNING ST
    MOVE "exact" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_std_dev" USING
        BY VALUE H-W BY REFERENCE A-VAL RETURNING ST
    MOVE 0.0 TO B-VAL
    MOVE "exact has zero std_dev" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    CALL "rm_uncertain_free" USING BY VALUE H-W
    CALL "rm_uncertain_exact_i64" USING
        BY VALUE WHOLE-OK BY REFERENCE H-W RETURNING ST
    MOVE "exact_i64 2^53" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_nominal" USING
        BY VALUE H-W BY REFERENCE A-VAL RETURNING ST
    MOVE WHOLE-WANT TO B-VAL
    MOVE "exact_i64 2^53 nominal" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    CALL "rm_uncertain_std_dev" USING
        BY VALUE H-W BY REFERENCE A-VAL RETURNING ST
    MOVE 0.0 TO B-VAL
    MOVE "exact_i64 2^53 has zero std_dev" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    CALL "rm_uncertain_free" USING BY VALUE H-W
    CALL "rm_uncertain_clone" USING
        BY VALUE H-Z BY REFERENCE H-W RETURNING ST
    MOVE "clone" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_neg" USING
        BY VALUE H-W BY REFERENCE H-SAVED RETURNING ST
    MOVE "neg" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_nominal" USING
        BY VALUE H-SAVED BY REFERENCE A-VAL RETURNING ST
    COMPUTE B-VAL = 0.0 - (NOM-X * NOM-Y)
    MOVE "nominal of the negation" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    CALL "rm_uncertain_free" USING BY VALUE H-SAVED
    CALL "rm_uncertain_free" USING BY VALUE H-W
    CALL "rm_uncertain_free" USING BY VALUE H-Z.

T-CORRELATION.
    *> covariance(x, x) is the variance, correlation(x, x) is one.
    CALL "rm_uncertain_covariance" USING
        BY VALUE H-X BY VALUE H-X BY REFERENCE A-VAL RETURNING ST
    MOVE "covariance" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_variance" USING
        BY VALUE H-X BY REFERENCE B-VAL RETURNING ST
    PERFORM CHECK-NEAR
    CALL "rm_uncertain_correlation" USING
        BY VALUE H-X BY VALUE H-X BY REFERENCE A-VAL RETURNING ST
    MOVE "correlation" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE 1.0 TO B-VAL
    PERFORM CHECK-NEAR.

T-CORRELATED-VALUES.
    *> Two correlated values: the covariance matrix comes back as put in.
    MOVE 1.5 TO NOMS(1)
    MOVE 2.5 TO NOMS(2)
    MOVE 0.25 TO COV(1)
    MOVE 0.125 TO COV(2)
    MOVE 0.125 TO COV(3)
    MOVE 0.5 TO COV(4)
    CALL "rm_uncertain_correlated_values" USING
        BY REFERENCE NOMS(1) BY REFERENCE COV(1)
        BY VALUE N-TWO BY REFERENCE HS(1) RETURNING ST
    MOVE "correlated_values" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_covariance_matrix" USING
        BY REFERENCE HS(1) BY VALUE N-TWO BY REFERENCE GOT(1)
        RETURNING ST
    MOVE "covariance_matrix" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE GOT(1) TO A-VAL
    MOVE COV(1) TO B-VAL
    PERFORM CHECK-NEAR
    MOVE GOT(2) TO A-VAL
    MOVE COV(2) TO B-VAL
    PERFORM CHECK-NEAR
    MOVE GOT(3) TO A-VAL
    MOVE COV(3) TO B-VAL
    PERFORM CHECK-NEAR
    MOVE GOT(4) TO A-VAL
    MOVE COV(4) TO B-VAL
    PERFORM CHECK-NEAR
    CALL "rm_uncertain_free" USING BY VALUE HS(1)
    CALL "rm_uncertain_free" USING BY VALUE HS(2).

T-ERRORS.
    *> Each call must give a status, and the process must go on.
    MOVE RM-UNCERTAIN-INVALID-STD-DEV TO WANT-STATUS
    MOVE "new with a negative std_dev" TO LABEL-TEXT
    SET H-W TO NULL
    CALL "rm_uncertain_new" USING
        BY VALUE NOM-X BY VALUE BAD-SD BY REFERENCE H-W RETURNING ST
    PERFORM CHECK-STATUS
    MOVE "output unchanged after an error" TO LABEL-TEXT
    IF H-W = NULL
        PERFORM PASSED
    ELSE
        PERFORM FAILED
    END-IF
    MOVE RM-UNCERTAIN-INEXACT-INTEGER TO WANT-STATUS
    MOVE "exact_i64 refuses 2^53 + 1" TO LABEL-TEXT
    SET H-W TO NULL
    CALL "rm_uncertain_exact_i64" USING
        BY VALUE WHOLE-BAD BY REFERENCE H-W RETURNING ST
    PERFORM CHECK-STATUS
    MOVE "output unchanged after exact_i64 error" TO LABEL-TEXT
    IF H-W = NULL
        PERFORM PASSED
    ELSE
        PERFORM FAILED
    END-IF
    MOVE RM-UNCERTAIN-NULL-POINTER TO WANT-STATUS
    MOVE "new with a null output" TO LABEL-TEXT
    CALL "rm_uncertain_new" USING
        BY VALUE NOM-X BY VALUE SD-X BY VALUE H-NULL RETURNING ST
    PERFORM CHECK-STATUS
    MOVE "add with a null input" TO LABEL-TEXT
    CALL "rm_uncertain_add" USING
        BY VALUE H-NULL BY VALUE H-X BY REFERENCE H-W RETURNING ST
    PERFORM CHECK-STATUS
    MOVE "sqrt with a null input" TO LABEL-TEXT
    CALL "rm_uncertain_sqrt" USING
        BY VALUE H-NULL BY REFERENCE H-W RETURNING ST
    PERFORM CHECK-STATUS
    MOVE "nominal with a null input" TO LABEL-TEXT
    CALL "rm_uncertain_nominal" USING
        BY VALUE H-NULL BY REFERENCE A-VAL RETURNING ST
    PERFORM CHECK-STATUS
    MOVE "monte_carlo with a null function" TO LABEL-TEXT
    SET NO-FN TO NULL
    CALL "rm_uncertain_monte_carlo" USING
        BY REFERENCE HS(1) BY VALUE N-ZERO BY VALUE NO-FN
        BY VALUE H-NULL BY VALUE SAMPLES BY VALUE SEED
        BY REFERENCE RM-UNCERTAIN-MC-RESULT RETURNING ST
    PERFORM CHECK-STATUS
    MOVE RM-UNCERTAIN-NOT-AN-INPUT TO WANT-STATUS
    MOVE "derivative of x with respect to a result" TO LABEL-TEXT
    CALL "rm_uncertain_mul" USING
        BY VALUE H-X BY VALUE H-Y BY REFERENCE H-Z RETURNING ST
    CALL "rm_uncertain_derivative" USING
        BY VALUE H-X BY VALUE H-Z BY REFERENCE A-VAL RETURNING ST
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_free" USING BY VALUE H-Z
    *> rm_uncertain_free(NULL) does nothing.
    CALL "rm_uncertain_free" USING BY VALUE H-NULL
    MOVE "free of a null handle goes on" TO LABEL-TEXT
    PERFORM PASSED
    CALL "rm_uncertain_free" USING BY VALUE H-X
    CALL "rm_uncertain_free" USING BY VALUE H-Y.

CHECK-STATUS.
    ADD 1 TO CHECKS
    IF ST = WANT-STATUS
        CONTINUE
    ELSE
        DISPLAY "FAIL " LABEL-TEXT " status " ST " want " WANT-STATUS
        ADD 1 TO FAILS
    END-IF.

CHECK-NEAR.
    ADD 1 TO CHECKS
    COMPUTE D-1 = A-VAL - B-VAL
    IF D-1 < 0.0
        COMPUTE D-1 = 0.0 - D-1
    END-IF
    IF D-1 > 0.000000001
        DISPLAY "FAIL " LABEL-TEXT
        ADD 1 TO FAILS
    END-IF.

PASSED.
    ADD 1 TO CHECKS.

FAILED.
    ADD 1 TO CHECKS
    DISPLAY "FAIL " LABEL-TEXT
    ADD 1 TO FAILS.
