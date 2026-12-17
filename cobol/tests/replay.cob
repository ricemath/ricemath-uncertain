      *> Replays every case of the oracle files through the C library.
      *> Reads the file written by cobol/tools/gen_replay.py (argument 1).
      *> A double is compared by its bits: two unsigned 32-bit halves.
      *> The halves are read in the byte order of the machine (little endian).
IDENTIFICATION DIVISION.
PROGRAM-ID. REPLAY.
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
01  W-HI                         BINARY-LONG UNSIGNED.
01  W-LO                         BINARY-LONG UNSIGNED.
01  CASE-ID                      PIC X(24).
01  CASE-FILE-NAME               PIC X(24).
01  N-IN                         BINARY-C-LONG UNSIGNED.
01  N-ALL                        BINARY-C-LONG UNSIGNED.
01  NI                           BINARY-LONG.
01  CI                           BINARY-LONG.
01  PI-COUNT                     BINARY-LONG.
01  MI                           BINARY-LONG.
01  K                            BINARY-LONG.
01  NOMS                         COMP-2 OCCURS 8.
01  COV                          COMP-2 OCCURS 64.
01  INH                          USAGE POINTER OCCURS 9.
01  ALLH                         USAGE POINTER OCCURS 9.
01  MAT-OUT                      COMP-2 OCCURS 81.
01  EXP-NOM-HI                   BINARY-LONG UNSIGNED.
01  EXP-NOM-LO                   BINARY-LONG UNSIGNED.
01  EXP-SD-HI                    BINARY-LONG UNSIGNED.
01  EXP-SD-LO                    BINARY-LONG UNSIGNED.
01  EXP-M-HI                     BINARY-LONG UNSIGNED OCCURS 81.
01  EXP-M-LO                     BINARY-LONG UNSIGNED OCCURS 81.
01  PROG-KIND                    PIC X OCCURS 64.
01  PROG-NAME                    PIC X(12) OCCURS 64.
01  PROG-HI                      BINARY-LONG UNSIGNED OCCURS 64.
01  PROG-LO                      BINARY-LONG UNSIGNED OCCURS 64.
01  PROG-INT                     BINARY-LONG OCCURS 64.
01  STK                          USAGE POINTER OCCURS 33.
01  SP                           BINARY-LONG.
01  H-A                          USAGE POINTER.
01  H-B                          USAGE POINTER.
01  H-R                          USAGE POINTER.
01  ST                           BINARY-LONG.
01  CASE-OK                      PIC X.
01  EXPECT-HI                    BINARY-LONG UNSIGNED.
01  EXPECT-LO                    BINARY-LONG UNSIGNED.
01  EXPONENT                     BINARY-LONG UNSIGNED.
01  MANTISSA-HI                  BINARY-LONG UNSIGNED.
01  ACTUAL-NAN                   PIC X.
01  D-VAL                        COMP-2.
01  I-VAL                        BINARY-LONG.
01  TOTAL-CASES                  BINARY-LONG VALUE 0.
01  TOTAL-FAILS                  BINARY-LONG VALUE 0.
01  SHOW-ID                      PIC Z(8)9.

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
    DISPLAY "replayed " TOTAL-CASES " cases, " TOTAL-FAILS " failures"
    MOVE 0 TO RETURN-CODE
    IF TOTAL-CASES = 0 OR TOTAL-FAILS > 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

HANDLE-LINE.
    MOVE SPACES TO TAG F1 F2 F3
    UNSTRING CASE-LINE DELIMITED BY ALL SPACE
        INTO TAG F1 F2 F3
    END-UNSTRING
    EVALUATE TAG
        WHEN "CASE"
            MOVE F1 TO CASE-ID
            MOVE F3 TO CASE-FILE-NAME
            COMPUTE N-IN = FUNCTION NUMVAL(F2)
            COMPUTE N-ALL = N-IN + 1
            MOVE 0 TO NI CI PI-COUNT MI
            MOVE "Y" TO CASE-OK
        WHEN "N"
            ADD 1 TO NI
            PERFORM LOAD-DOUBLE-F1
            MOVE DBL TO NOMS(NI)
        WHEN "V"
            ADD 1 TO CI
            PERFORM LOAD-DOUBLE-F1
            MOVE DBL TO COV(CI)
        WHEN "P"
            ADD 1 TO PI-COUNT
            MOVE F1(1:1) TO PROG-KIND(PI-COUNT)
            EVALUATE F1(1:1)
                WHEN "I"
                    COMPUTE PROG-INT(PI-COUNT) = FUNCTION NUMVAL(F2)
                WHEN "W"
                    COMPUTE PROG-INT(PI-COUNT) = FUNCTION NUMVAL(F2)
                WHEN "O"
                    MOVE F2 TO PROG-NAME(PI-COUNT)
                WHEN "C"
                    COMPUTE PROG-HI(PI-COUNT) = FUNCTION NUMVAL(F2)
                    COMPUTE PROG-LO(PI-COUNT) = FUNCTION NUMVAL(F3)
            END-EVALUATE
        WHEN "E"
            IF F1(1:3) = "nom"
                COMPUTE EXP-NOM-HI = FUNCTION NUMVAL(F2)
                COMPUTE EXP-NOM-LO = FUNCTION NUMVAL(F3)
            ELSE
                COMPUTE EXP-SD-HI = FUNCTION NUMVAL(F2)
                COMPUTE EXP-SD-LO = FUNCTION NUMVAL(F3)
            END-IF
        WHEN "M"
            ADD 1 TO MI
            COMPUTE EXP-M-HI(MI) = FUNCTION NUMVAL(F1)
            COMPUTE EXP-M-LO(MI) = FUNCTION NUMVAL(F2)
        WHEN "END"
            PERFORM RUN-CASE
    END-EVALUATE.

LOAD-DOUBLE-F1.
    COMPUTE DB-HI = FUNCTION NUMVAL(F1)
    COMPUTE DB-LO = FUNCTION NUMVAL(F2).

RUN-CASE.
    ADD 1 TO TOTAL-CASES
    MOVE 0 TO SP
    *> Inputs with their covariance matrix.
    CALL "rm_uncertain_correlated_values" USING
        BY REFERENCE NOMS(1) BY REFERENCE COV(1)
        BY VALUE N-IN BY REFERENCE INH(1)
        RETURNING ST
    IF ST NOT = 0
        PERFORM CASE-FAILED
        EXIT PARAGRAPH
    END-IF
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > PI-COUNT OR CASE-OK = "N"
        PERFORM RUN-TOKEN
    END-PERFORM
    IF CASE-OK = "Y"
        MOVE STK(1) TO H-R
        PERFORM CHECK-RESULT
        MOVE H-R TO ALLH(1)
        PERFORM VARYING K FROM 1 BY 1 UNTIL K > N-IN
            MOVE INH(K) TO ALLH(K + 1)
        END-PERFORM
        CALL "rm_uncertain_covariance_matrix" USING
            BY REFERENCE ALLH(1) BY VALUE N-ALL
            BY REFERENCE MAT-OUT(1)
            RETURNING ST
        IF ST NOT = 0
            PERFORM CASE-FAILED
        ELSE
            PERFORM VARYING K FROM 1 BY 1 UNTIL K > N-ALL * N-ALL
                MOVE MAT-OUT(K) TO DBL
                MOVE EXP-M-HI(K) TO EXPECT-HI
                MOVE EXP-M-LO(K) TO EXPECT-LO
                PERFORM COMPARE-BITS
            END-PERFORM
        END-IF
        CALL "rm_uncertain_free" USING BY VALUE H-R
    END-IF
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > N-IN
        CALL "rm_uncertain_free" USING BY VALUE INH(K)
    END-PERFORM
    IF CASE-OK = "N"
        ADD 1 TO TOTAL-FAILS
        MOVE FUNCTION NUMVAL(CASE-ID) TO SHOW-ID
        DISPLAY "FAIL " CASE-FILE-NAME " case " SHOW-ID
    END-IF.

CASE-FAILED.
    MOVE "N" TO CASE-OK.

CHECK-RESULT.
    CALL "rm_uncertain_nominal" USING
        BY VALUE H-R BY REFERENCE DBL RETURNING ST
    MOVE EXP-NOM-HI TO EXPECT-HI
    MOVE EXP-NOM-LO TO EXPECT-LO
    PERFORM COMPARE-BITS
    CALL "rm_uncertain_std_dev" USING
        BY VALUE H-R BY REFERENCE DBL RETURNING ST
    MOVE EXP-SD-HI TO EXPECT-HI
    MOVE EXP-SD-LO TO EXPECT-LO
    PERFORM COMPARE-BITS.

COMPARE-BITS.
    *> DBL holds the actual value. 4294967295 4294967295 means any NaN.
    COMPUTE EXPONENT = FUNCTION MOD(DB-HI / 1048576, 2048)
    COMPUTE MANTISSA-HI = FUNCTION MOD(DB-HI, 1048576)
    MOVE "N" TO ACTUAL-NAN
    IF EXPONENT = 2047 AND (MANTISSA-HI > 0 OR DB-LO > 0)
        MOVE "Y" TO ACTUAL-NAN
    END-IF
    IF EXPECT-HI = 4294967295 AND EXPECT-LO = 4294967295
        IF ACTUAL-NAN = "N"
            MOVE "N" TO CASE-OK
        END-IF
    ELSE
        IF DB-HI NOT = EXPECT-HI OR DB-LO NOT = EXPECT-LO
            MOVE "N" TO CASE-OK
        END-IF
    END-IF.

RUN-TOKEN.
    EVALUATE PROG-KIND(K)
        WHEN "I"
            COMPUTE I-VAL = PROG-INT(K) + 1
            CALL "rm_uncertain_clone" USING
                BY VALUE INH(I-VAL) BY REFERENCE H-R RETURNING ST
            PERFORM PUSH-RESULT
        WHEN "C"
            MOVE PROG-HI(K) TO DB-HI
            MOVE PROG-LO(K) TO DB-LO
            MOVE DBL TO D-VAL
            CALL "rm_uncertain_exact" USING
                BY VALUE D-VAL BY REFERENCE H-R RETURNING ST
            PERFORM PUSH-RESULT
        WHEN "L"
            PERFORM POP-TWO
            CALL "rm_uncertain_nominal" USING
                BY VALUE H-B BY REFERENCE D-VAL RETURNING ST
            CALL "rm_uncertain_log" USING
                BY VALUE H-A BY VALUE D-VAL BY REFERENCE H-R
                RETURNING ST
            PERFORM FREE-TWO-PUSH
        WHEN "F"
            PERFORM POP-TWO
            CALL "rm_uncertain_nominal" USING
                BY VALUE H-B BY REFERENCE D-VAL RETURNING ST
            CALL "rm_uncertain_powf" USING
                BY VALUE H-A BY VALUE D-VAL BY REFERENCE H-R
                RETURNING ST
            PERFORM FREE-TWO-PUSH
        WHEN "W"
            PERFORM POP-ONE
            MOVE PROG-INT(K) TO I-VAL
            CALL "rm_uncertain_powi" USING
                BY VALUE H-A BY VALUE I-VAL BY REFERENCE H-R
                RETURNING ST
            PERFORM FREE-ONE-PUSH
        WHEN "O"
            PERFORM RUN-OPERATION
    END-EVALUATE.

RUN-OPERATION.
    EVALUATE PROG-NAME(K)
        WHEN "add" WHEN "sub" WHEN "mul" WHEN "div"
        WHEN "pow" WHEN "atan2" WHEN "hypot"
            PERFORM POP-TWO
            PERFORM BINARY-CALL
            PERFORM FREE-TWO-PUSH
        WHEN OTHER
            PERFORM POP-ONE
            PERFORM UNARY-CALL
            PERFORM FREE-ONE-PUSH
    END-EVALUATE.

BINARY-CALL.
    EVALUATE PROG-NAME(K)
        WHEN "add" CALL "rm_uncertain_add" USING BY VALUE H-A BY VALUE H-B BY REFERENCE H-R RETURNING ST
        WHEN "sub" CALL "rm_uncertain_sub" USING BY VALUE H-A BY VALUE H-B BY REFERENCE H-R RETURNING ST
        WHEN "mul" CALL "rm_uncertain_mul" USING BY VALUE H-A BY VALUE H-B BY REFERENCE H-R RETURNING ST
        WHEN "div" CALL "rm_uncertain_div" USING BY VALUE H-A BY VALUE H-B BY REFERENCE H-R RETURNING ST
        WHEN "pow" CALL "rm_uncertain_pow" USING BY VALUE H-A BY VALUE H-B BY REFERENCE H-R RETURNING ST
        WHEN "atan2" CALL "rm_uncertain_atan2" USING BY VALUE H-A BY VALUE H-B BY REFERENCE H-R RETURNING ST
        WHEN "hypot" CALL "rm_uncertain_hypot" USING BY VALUE H-A BY VALUE H-B BY REFERENCE H-R RETURNING ST
    END-EVALUATE.

UNARY-CALL.
    EVALUATE PROG-NAME(K)
        WHEN "neg" CALL "rm_uncertain_neg" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "exp" CALL "rm_uncertain_exp" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "exp2" CALL "rm_uncertain_exp2" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "exp_m1" CALL "rm_uncertain_exp_m1" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "ln" CALL "rm_uncertain_ln" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "ln_1p" CALL "rm_uncertain_ln_1p" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "log10" CALL "rm_uncertain_log10" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "log2" CALL "rm_uncertain_log2" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "sqrt" CALL "rm_uncertain_sqrt" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "cbrt" CALL "rm_uncertain_cbrt" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "sin" CALL "rm_uncertain_sin" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "cos" CALL "rm_uncertain_cos" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "tan" CALL "rm_uncertain_tan" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "asin" CALL "rm_uncertain_asin" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "acos" CALL "rm_uncertain_acos" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "atan" CALL "rm_uncertain_atan" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "sinh" CALL "rm_uncertain_sinh" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "cosh" CALL "rm_uncertain_cosh" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "tanh" CALL "rm_uncertain_tanh" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "asinh" CALL "rm_uncertain_asinh" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "acosh" CALL "rm_uncertain_acosh" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "atanh" CALL "rm_uncertain_atanh" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "abs" CALL "rm_uncertain_abs" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "erf" CALL "rm_uncertain_erf" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "erfc" CALL "rm_uncertain_erfc" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN "gamma" CALL "rm_uncertain_gamma" USING BY VALUE H-A BY REFERENCE H-R RETURNING ST
        WHEN OTHER MOVE 7 TO ST
    END-EVALUATE.

PUSH-RESULT.
    IF ST NOT = 0
        MOVE "N" TO CASE-OK
    ELSE
        ADD 1 TO SP
        MOVE H-R TO STK(SP)
    END-IF.

POP-ONE.
    MOVE STK(SP) TO H-A
    SUBTRACT 1 FROM SP.

POP-TWO.
    MOVE STK(SP) TO H-B
    SUBTRACT 1 FROM SP
    MOVE STK(SP) TO H-A
    SUBTRACT 1 FROM SP.

FREE-ONE-PUSH.
    CALL "rm_uncertain_free" USING BY VALUE H-A
    PERFORM PUSH-RESULT.

FREE-TWO-PUSH.
    CALL "rm_uncertain_free" USING BY VALUE H-A
    CALL "rm_uncertain_free" USING BY VALUE H-B
    PERFORM PUSH-RESULT.
