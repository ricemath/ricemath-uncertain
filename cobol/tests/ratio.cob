      *> Ratio interval through the C library: replays tests/fixtures/ratio.json, checks that a
      *> limit that does not exist has a flag of "N", and checks the correlation of shared inputs.
      *> Reads the file written by cobol/tools/gen_ratio.py (argument 1).
IDENTIFICATION DIVISION.
PROGRAM-ID. RATIO.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT CASE-FILE ASSIGN TO DYNAMIC CASE-PATH
        ORGANIZATION IS LINE SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD  CASE-FILE.
01  CASE-LINE                    PIC X(120).
WORKING-STORAGE SECTION.
COPY RMSTATUS.
COPY RMRATIO.
01  CASE-PATH                    PIC X(256).
01  EOF-FLAG                     PIC X VALUE "N".
01  TAG                          PIC X(8).
01  F1                           PIC X(24).
01  F2                           PIC X(24).
01  F3                           PIC X(24).
01  DBL-BITS.
    05  DB-LO                    BINARY-LONG UNSIGNED.
    05  DB-HI                    BINARY-LONG UNSIGNED.
01  DBL REDEFINES DBL-BITS       COMP-2.
01  EXPONENT                     BINARY-LONG UNSIGNED.
01  MANTISSA-HI                  BINARY-LONG UNSIGNED.
01  IS-NAN                       PIC X.
01  TOL                          COMP-2.
01  WANT-KIND                    BINARY-LONG.
01  IN-NO                        BINARY-LONG.
01  IN-VAL                       COMP-2 OCCURS 6.
01  WANT-LOW-PRESENT             PIC X.
01  WANT-LOW                     COMP-2.
01  WANT-HIGH-PRESENT            PIC X.
01  WANT-HIGH                    COMP-2.
01  SCALE-MAX                    COMP-2.
01  DIFF                         COMP-2.
01  LIMIT-VALUE                  COMP-2.
01  ST                           BINARY-LONG.
01  CASE-OK                      PIC X.
01  TOTAL-CASES                  BINARY-LONG VALUE 0.
01  TOTAL-FAILS                  BINARY-LONG VALUE 0.
01  H-X                          USAGE POINTER.
01  H-Y                          USAGE POINTER.
01  H-A                          USAGE POINTER.
01  NOM-A                        COMP-2.
01  SD-A                         COMP-2.
01  SD-X                         COMP-2.
01  RHO                          COMP-2.
01  SAVED-KIND                   BINARY-LONG.
01  SAVED-LOW                    COMP-2.
01  SAVED-HIGH                   COMP-2.
01  V-ARGS.
    05  V-A                      COMP-2.
    05  V-UA                     COMP-2.
    05  V-B                      COMP-2.
    05  V-UB                     COMP-2.
    05  V-RHO                    COMP-2.
    05  V-K                      COMP-2.

PROCEDURE DIVISION.
MAIN-PARA.
    ACCEPT CASE-PATH FROM COMMAND-LINE
    OPEN INPUT CASE-FILE
    PERFORM UNTIL EOF-FLAG = "Y"
        READ CASE-FILE
            AT END MOVE "Y" TO EOF-FLAG
            NOT AT END PERFORM HANDLE-LINE
        END-READ
    END-PERFORM
    CLOSE CASE-FILE
    PERFORM CHECK-ABSENT
    PERFORM CHECK-SHARED
    DISPLAY "ratio replayed " TOTAL-CASES " cases, " TOTAL-FAILS " failures"
    MOVE 0 TO RETURN-CODE
    IF TOTAL-CASES < 400 OR TOTAL-FAILS > 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

HANDLE-LINE.
    MOVE SPACES TO TAG F1 F2 F3
    UNSTRING CASE-LINE DELIMITED BY ALL SPACE
        INTO TAG F1 F2 F3
    END-UNSTRING
    EVALUATE TAG
        WHEN "T"
            PERFORM LOAD-F1-F2
            MOVE DBL TO TOL
        WHEN "CASE"
            COMPUTE WANT-KIND = FUNCTION NUMVAL(F1)
            MOVE 0 TO IN-NO
        WHEN "N"
            ADD 1 TO IN-NO
            PERFORM LOAD-F1-F2
            MOVE DBL TO IN-VAL(IN-NO)
        WHEN "L"
            MOVE F1(1:1) TO WANT-LOW-PRESENT
            PERFORM LOAD-F2-F3
            MOVE DBL TO WANT-LOW
        WHEN "H"
            MOVE F1(1:1) TO WANT-HIGH-PRESENT
            PERFORM LOAD-F2-F3
            MOVE DBL TO WANT-HIGH
        WHEN "END"
            PERFORM RUN-CASE
    END-EVALUATE.

LOAD-F1-F2.
    COMPUTE DB-HI = FUNCTION NUMVAL(F1)
    COMPUTE DB-LO = FUNCTION NUMVAL(F2).

LOAD-F2-F3.
    COMPUTE DB-HI = FUNCTION NUMVAL(F2)
    COMPUTE DB-LO = FUNCTION NUMVAL(F3).

RUN-CASE.
    ADD 1 TO TOTAL-CASES
    MOVE "Y" TO CASE-OK
    CALL "rm_uncertain_ratio_interval" USING
        BY VALUE IN-VAL(1) BY VALUE IN-VAL(2) BY VALUE IN-VAL(3)
        BY VALUE IN-VAL(4) BY VALUE IN-VAL(5) BY VALUE IN-VAL(6)
        BY REFERENCE RM-UNCERTAIN-RATIO-RESULT RETURNING ST
    IF ST NOT = RM-UNCERTAIN-OK OR RM-RATIO-KIND NOT = WANT-KIND
        MOVE "N" TO CASE-OK
    ELSE
        PERFORM MAKE-VIEW
        MOVE 0 TO SCALE-MAX
        IF WANT-LOW-PRESENT = "Y" AND FUNCTION ABS(WANT-LOW) > SCALE-MAX
            MOVE FUNCTION ABS(WANT-LOW) TO SCALE-MAX
        END-IF
        IF WANT-HIGH-PRESENT = "Y" AND FUNCTION ABS(WANT-HIGH) > SCALE-MAX
            MOVE FUNCTION ABS(WANT-HIGH) TO SCALE-MAX
        END-IF
        IF RM-VIEW-LOW-PRESENT NOT = WANT-LOW-PRESENT
            OR RM-VIEW-HIGH-PRESENT NOT = WANT-HIGH-PRESENT
            MOVE "N" TO CASE-OK
        END-IF
        IF CASE-OK = "Y" AND WANT-LOW-PRESENT = "Y"
            COMPUTE DIFF = FUNCTION ABS(RM-VIEW-LOW - WANT-LOW)
            IF DIFF > TOL * SCALE-MAX
                MOVE "N" TO CASE-OK
            END-IF
        END-IF
        IF CASE-OK = "Y" AND WANT-HIGH-PRESENT = "Y"
            COMPUTE DIFF = FUNCTION ABS(RM-VIEW-HIGH - WANT-HIGH)
            IF DIFF > TOL * SCALE-MAX
                MOVE "N" TO CASE-OK
            END-IF
        END-IF
    END-IF
    IF CASE-OK = "N"
        ADD 1 TO TOTAL-FAILS
        DISPLAY "FAIL ratio case " TOTAL-CASES " kind " WANT-KIND
    END-IF.

MAKE-VIEW.
    *> Copy each limit into RM-RATIO-VIEW. A NaN limit gets the flag "N" and the number 0.
    MOVE RM-RATIO-LOW TO DBL
    PERFORM TEST-NAN
    IF IS-NAN = "Y"
        MOVE "N" TO RM-VIEW-LOW-PRESENT
        MOVE 0 TO RM-VIEW-LOW
    ELSE
        MOVE "Y" TO RM-VIEW-LOW-PRESENT
        MOVE RM-RATIO-LOW TO RM-VIEW-LOW
    END-IF
    MOVE RM-RATIO-HIGH TO DBL
    PERFORM TEST-NAN
    IF IS-NAN = "Y"
        MOVE "N" TO RM-VIEW-HIGH-PRESENT
        MOVE 0 TO RM-VIEW-HIGH
    ELSE
        MOVE "Y" TO RM-VIEW-HIGH-PRESENT
        MOVE RM-RATIO-HIGH TO RM-VIEW-HIGH
    END-IF.

TEST-NAN.
    *> DBL holds the value: NaN has the exponent 2047 and a mantissa that is not zero.
    COMPUTE EXPONENT = FUNCTION MOD(DB-HI / 1048576, 2048)
    COMPUTE MANTISSA-HI = FUNCTION MOD(DB-HI, 1048576)
    MOVE "N" TO IS-NAN
    IF EXPONENT = 2047 AND (MANTISSA-HI > 0 OR DB-LO > 0)
        MOVE "Y" TO IS-NAN
    END-IF.

CALL-RATIO.
    CALL "rm_uncertain_ratio_interval" USING
        BY VALUE V-A BY VALUE V-UA BY VALUE V-B BY VALUE V-UB BY VALUE V-RHO BY VALUE V-K
        BY REFERENCE RM-UNCERTAIN-RATIO-RESULT RETURNING ST.

CHECK-ABSENT.
    *> Everything is within the noise: kind Unlimited, no limit at all.
    MOVE 0.0 TO V-A
    MOVE 1.0 TO V-UA
    MOVE 0.0 TO V-B
    MOVE 1.0 TO V-UB
    MOVE 0.0 TO V-RHO
    MOVE 1.96 TO V-K
    PERFORM CALL-RATIO
    PERFORM MAKE-VIEW
    ADD 1 TO TOTAL-CASES
    IF ST NOT = RM-UNCERTAIN-OK OR RM-RATIO-KIND NOT = RM-UNCERTAIN-RATIO-UNLIMITED
        OR RM-VIEW-LOW-PRESENT NOT = "N" OR RM-VIEW-HIGH-PRESENT NOT = "N"
        ADD 1 TO TOTAL-FAILS
        DISPLAY "FAIL unlimited"
    END-IF
    *> b is within 1.2 sigma of zero: kind Outside, both limits exist.
    MOVE 10.0 TO V-A
    MOVE 0.5 TO V-UA
    MOVE 4.0 TO V-B
    MOVE 2.4 TO V-UB
    MOVE 0.0 TO V-RHO
    MOVE 1.96 TO V-K
    PERFORM CALL-RATIO
    PERFORM MAKE-VIEW
    ADD 1 TO TOTAL-CASES
    IF ST NOT = RM-UNCERTAIN-OK OR RM-RATIO-KIND NOT = RM-UNCERTAIN-RATIO-OUTSIDE
        OR RM-VIEW-LOW-PRESENT NOT = "Y" OR RM-VIEW-HIGH-PRESENT NOT = "Y"
        ADD 1 TO TOTAL-FAILS
        DISPLAY "FAIL outside"
    END-IF
    *> b = 0 with u_b = 0 is an error and writes nothing.
    MOVE 10.0 TO V-A
    MOVE 0.5 TO V-UA
    MOVE 0.0 TO V-B
    MOVE 0.0 TO V-UB
    MOVE 0.0 TO V-RHO
    MOVE 2.0 TO V-K
    PERFORM CALL-RATIO
    ADD 1 TO TOTAL-CASES
    IF ST NOT = RM-UNCERTAIN-RATIO-ZERO-DENOMINATOR
        ADD 1 TO TOTAL-FAILS
        DISPLAY "FAIL zero denominator status " ST
    END-IF.

CHECK-SHARED.
    *> a = x + y and b = x share x, so the correlation is u_x / u_a.
    MOVE 10.0 TO V-A
    MOVE 0.5 TO V-UA
    MOVE 1.0 TO V-B
    MOVE 0.3 TO V-UB
    MOVE 2.0 TO V-K
    CALL "rm_uncertain_new" USING
        BY VALUE V-A BY VALUE V-UA BY REFERENCE H-X RETURNING ST
    CALL "rm_uncertain_new" USING
        BY VALUE V-B BY VALUE V-UB BY REFERENCE H-Y RETURNING ST
    CALL "rm_uncertain_add" USING
        BY VALUE H-X BY VALUE H-Y BY REFERENCE H-A RETURNING ST
    CALL "rm_uncertain_ratio_interval_of" USING
        BY VALUE H-A BY VALUE H-X BY VALUE V-K
        BY REFERENCE RM-UNCERTAIN-RATIO-RESULT RETURNING ST
    MOVE RM-RATIO-KIND TO SAVED-KIND
    MOVE RM-RATIO-LOW TO SAVED-LOW
    MOVE RM-RATIO-HIGH TO SAVED-HIGH
    ADD 1 TO TOTAL-CASES
    IF ST NOT = RM-UNCERTAIN-OK
        ADD 1 TO TOTAL-FAILS
        DISPLAY "FAIL ratio_interval_of status " ST
    END-IF
    CALL "rm_uncertain_nominal" USING BY VALUE H-A BY REFERENCE NOM-A RETURNING ST
    CALL "rm_uncertain_std_dev" USING BY VALUE H-A BY REFERENCE SD-A RETURNING ST
    COMPUTE V-RHO = 0.5 / SD-A
    MOVE NOM-A TO V-A
    MOVE SD-A TO V-UA
    MOVE 10.0 TO V-B
    MOVE 0.5 TO V-UB
    PERFORM CALL-RATIO
    ADD 1 TO TOTAL-CASES
    COMPUTE DIFF = FUNCTION ABS(SAVED-LOW - RM-RATIO-LOW)
        + FUNCTION ABS(SAVED-HIGH - RM-RATIO-HIGH)
    IF SAVED-KIND NOT = RM-RATIO-KIND OR DIFF > 0.000000001 * FUNCTION ABS(RM-RATIO-HIGH)
        ADD 1 TO TOTAL-FAILS
        DISPLAY "FAIL shared inputs differ from the call with numbers"
    END-IF
    CALL "rm_uncertain_free" USING BY VALUE H-A
    CALL "rm_uncertain_free" USING BY VALUE H-Y
    CALL "rm_uncertain_free" USING BY VALUE H-X.
