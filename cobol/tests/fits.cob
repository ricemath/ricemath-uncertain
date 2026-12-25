      *> Fits and weighted mean: direct calls of the 18 functions that the COBOL page lists.
      *> No expected number is typed here. Each result is compared with the result of another
      *> function of the C library, or with a value that is computed in this program from
      *> the input. Each function also gets one invalid input.
IDENTIFICATION DIVISION.
PROGRAM-ID. FITS.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSTATUS.
COPY RMTYPES.
COPY RMFITS.
01  DATA-TABLES.
    05  XS                       COMP-2 OCCURS 6.
    05  YS                       COMP-2 OCCURS 6.
    05  SXS                      COMP-2 OCCURS 6.
    05  SX0                      COMP-2 OCCURS 6.
    05  SYS                      COMP-2 OCCURS 6.
    05  DES                      COMP-2 OCCURS 12.
    05  COVY                     COMP-2 OCCURS 36.
    05  PA                       COMP-2 OCCURS 4.
    05  CA                       COMP-2 OCCURS 16.
    05  PB                       COMP-2 OCCURS 4.
    05  CB                       COMP-2 OCCURS 16.
    05  WORK                     COMP-2 OCCURS 400.
    05  VALS                     COMP-2 OCCURS 4.
    05  US                       COMP-2 OCCURS 4.
    05  WTS                      COMP-2 OCCURS 4.
    05  COVM                     COMP-2 OCCURS 16.
    05  HS                       USAGE POINTER OCCURS 4.
01  H-NULL                       USAGE POINTER VALUE NULL.
01  H-OUT                        USAGE POINTER.
01  N-PTS                        BINARY-C-LONG UNSIGNED VALUE 6.
01  N-FOUR                       BINARY-C-LONG UNSIGNED VALUE 4.
01  N-TWO                        BINARY-C-LONG UNSIGNED VALUE 2.
01  N-ONE                        BINARY-C-LONG UNSIGNED VALUE 1.
01  N-ZERO                       BINARY-C-LONG UNSIGNED VALUE 0.
01  DEGREE-ONE                   BINARY-C-LONG UNSIGNED VALUE 1.
01  WORK-LEN                     BINARY-C-LONG UNSIGNED VALUE 400.
01  NEEDED                       BINARY-C-LONG UNSIGNED.
01  WANT-NEEDED                  BINARY-C-LONG UNSIGNED.
01  NO-SCALE                     BINARY-LONG VALUE 0.
01  LINE-KIND                    BINARY-LONG.
01  AGREES                       BINARY-LONG.
01  ZERO-SD                      COMP-2 VALUE 0.0.
01  ONE-K                        COMP-2 VALUE 1.0.
01  NO-CORR                      COMP-2 VALUE 0.0.
01  X-AT                         COMP-2.
01  IDX                          BINARY-LONG.
01  IDX2                         BINARY-LONG.
01  ST                           BINARY-LONG.
01  D-1                          COMP-2.
01  A-VAL                        COMP-2.
01  B-VAL                        COMP-2.
01  C-VAL                        COMP-2.
01  SUM-VAL                      COMP-2.
01  TOL                          COMP-2 VALUE 0.000001.
01  SAVED-SD                     COMP-2.
01  LABEL-TEXT                   PIC X(48).
01  FAILS                        BINARY-LONG VALUE 0.
01  CHECKS                       BINARY-LONG VALUE 0.
01  WANT-STATUS                  BINARY-LONG.
PROCEDURE DIVISION.
MAIN.
    PERFORM SET-UP-DATA
    PERFORM T-LINE-FITS
    PERFORM T-LINE-FIT-ERRORS
    PERFORM T-SCATTER
    PERFORM T-BCES
    PERFORM T-BAYES
    PERFORM T-MEAN
    PERFORM T-MEAN-ERRORS
    DISPLAY "fits: " CHECKS " checks, " FAILS " failed"
    *> A CALL to a C function sets RETURN-CODE to its result: reset it first.
    MOVE 0 TO RETURN-CODE
    IF FAILS > 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

SET-UP-DATA.
    *> Six points near a line. The offsets come from the sine of the index.
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 6
        COMPUTE XS(IDX) = IDX
        COMPUTE YS(IDX) = 2.0 + 3.0 * IDX + 0.3 * FUNCTION SIN(IDX * 1.7)
        MOVE 0.05 TO SYS(IDX)
        MOVE 0.02 TO SXS(IDX)
        MOVE 0.0 TO SX0(IDX)
        COMPUTE DES(2 * (IDX - 1) + 1) = 1.0
        COMPUTE DES(2 * (IDX - 1) + 2) = XS(IDX)
    END-PERFORM
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 36
        MOVE 0.0 TO COVY(IDX)
    END-PERFORM
    *> The covariance of the y values is diagonal: the squares of the uncertainties.
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 6
        COMPUTE COVY(6 * (IDX - 1) + IDX) = SYS(IDX) * SYS(IDX)
    END-PERFORM
    MOVE 1.0 TO VALS(1)
    MOVE 1.1 TO VALS(2)
    MOVE 0.9 TO VALS(3)
    MOVE 1.05 TO VALS(4)
    MOVE 0.1 TO US(1)
    MOVE 0.2 TO US(2)
    MOVE 0.1 TO US(3)
    MOVE 0.4 TO US(4).

T-LINE-FITS.
    MOVE RM-UNCERTAIN-OK TO WANT-STATUS
    CALL "rm_uncertain_fit_line_weighted" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SYS(1)
        BY VALUE N-PTS BY VALUE NO-SCALE
        BY REFERENCE PA(1) BY REFERENCE CA(1)
        BY REFERENCE RM-UNCERTAIN-FIT-STATS RETURNING ST
    MOVE "fit_line_weighted" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE RM-FIT-CHI2 TO C-VAL
    *> A polynomial of degree one is the same line.
    CALL "rm_uncertain_fit_polynomial" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SYS(1)
        BY VALUE N-PTS BY VALUE DEGREE-ONE BY VALUE NO-SCALE
        BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE WORK(1) BY VALUE WORK-LEN
        BY REFERENCE RM-UNCERTAIN-FIT-STATS RETURNING ST
    MOVE "fit_polynomial" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    PERFORM SAME-LINE
    MOVE C-VAL TO B-VAL
    MOVE RM-FIT-CHI2 TO A-VAL
    MOVE "fit_polynomial chi2 is the chi2 of the line" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    *> The linear model with the design 1, x is the same line.
    PERFORM CLEAR-PB
    CALL "rm_uncertain_fit_linear_model" USING
        BY REFERENCE DES(1) BY VALUE N-TWO
        BY REFERENCE YS(1) BY REFERENCE SYS(1)
        BY VALUE N-PTS BY VALUE NO-SCALE
        BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE WORK(1) BY VALUE WORK-LEN
        BY REFERENCE RM-UNCERTAIN-FIT-STATS RETURNING ST
    MOVE "fit_linear_model" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    PERFORM SAME-LINE
    *> The generalised fit with a diagonal covariance is the same line.
    PERFORM CLEAR-PB
    CALL "rm_uncertain_fit_gls" USING
        BY REFERENCE DES(1) BY VALUE N-TWO
        BY REFERENCE YS(1) BY REFERENCE COVY(1)
        BY VALUE N-PTS BY VALUE NO-SCALE
        BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE WORK(1) BY VALUE WORK-LEN
        BY REFERENCE RM-UNCERTAIN-FIT-STATS RETURNING ST
    MOVE "fit_gls" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    PERFORM SAME-LINE
    *> Zero uncertainty in x gives the weighted line.
    PERFORM CLEAR-PB
    CALL "rm_uncertain_fit_line_york" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SX0(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-PTS
        BY VALUE NO-SCALE BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE RM-UNCERTAIN-FIT-STATS RETURNING ST
    MOVE "fit_line_york with zero x uncertainty" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    PERFORM SAME-LINE
    *> The size of the work area of the general fit: n*n + n*p + n + p*p doubles.
    CALL "rm_uncertain_fit_work_len_gls" USING
        BY VALUE N-PTS BY VALUE N-TWO BY REFERENCE NEEDED RETURNING ST
    MOVE "fit_work_len_gls" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    COMPUTE WANT-NEEDED = 6 * 6 + 6 * 2 + 6 + 2 * 2
    ADD 1 TO CHECKS
    IF NEEDED NOT = WANT-NEEDED
        DISPLAY "FAIL fit_work_len_gls value"
        ADD 1 TO FAILS
    END-IF
    *> The work area of the normal equations: p*p doubles.
    CALL "rm_uncertain_fit_work_len_normal" USING
        BY VALUE N-TWO BY REFERENCE NEEDED RETURNING ST
    MOVE "fit_work_len_normal" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    COMPUTE WANT-NEEDED = 2 * 2
    ADD 1 TO CHECKS
    IF NEEDED NOT = WANT-NEEDED
        DISPLAY "FAIL fit_work_len_normal value"
        ADD 1 TO FAILS
    END-IF
    *> The line at x: value is a + b x. The variance is c11 + 2 x c12 + x x c22.
    MOVE XS(2) TO X-AT
    CALL "rm_uncertain_line_predict" USING
        BY REFERENCE PA(1) BY REFERENCE CA(1) BY VALUE X-AT
        BY REFERENCE A-VAL BY REFERENCE C-VAL RETURNING ST
    MOVE "line_predict" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    COMPUTE B-VAL = PA(1) + PA(2) * X-AT
    PERFORM CHECK-NEAR
    MOVE C-VAL TO A-VAL
    COMPUTE B-VAL = FUNCTION SQRT(CA(1) + 2.0 * X-AT * CA(2) + X-AT * X-AT * CA(4))
    MOVE "line_predict deviation" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    *> Two correlated handles that hold the parameters.
    CALL "rm_uncertain_fit_parameters" USING
        BY REFERENCE PA(1) BY REFERENCE CA(1) BY VALUE N-TWO
        BY REFERENCE HS(1) RETURNING ST
    MOVE "fit_parameters" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_nominal" USING
        BY VALUE HS(2) BY REFERENCE A-VAL RETURNING ST
    MOVE PA(2) TO B-VAL
    MOVE "fit_parameters nominal of the slope" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    CALL "rm_uncertain_correlation" USING
        BY VALUE HS(1) BY VALUE HS(2) BY REFERENCE A-VAL RETURNING ST
    COMPUTE B-VAL = CA(2) / FUNCTION SQRT(CA(1) * CA(4))
    MOVE "fit_parameters correlation of the two" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    CALL "rm_uncertain_free" USING BY VALUE HS(1)
    CALL "rm_uncertain_free" USING BY VALUE HS(2).

CLEAR-PB.
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 4
        MOVE 0.0 TO PB(IDX)
    END-PERFORM
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 16
        MOVE 0.0 TO CB(IDX)
    END-PERFORM.

SAME-LINE.
    *> The line in PB and CB is the line in PA and CA.
    MOVE "same parameters" TO LABEL-TEXT
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 2
        MOVE PB(IDX) TO A-VAL
        MOVE PA(IDX) TO B-VAL
        PERFORM CHECK-NEAR
    END-PERFORM
    MOVE "same covariance" TO LABEL-TEXT
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 4
        MOVE CB(IDX) TO A-VAL
        MOVE CA(IDX) TO B-VAL
        PERFORM CHECK-NEAR
    END-PERFORM.

T-LINE-FIT-ERRORS.
    *> A negative uncertainty gives status 13 and the call writes nothing.
    MOVE SYS(1) TO SAVED-SD
    MOVE -1.0 TO SYS(1)
    MOVE 0.0 TO PB(1)
    MOVE RM-UNCERTAIN-FIT-INVALID-UNCERTAINTY TO WANT-STATUS
    CALL "rm_uncertain_fit_line_weighted" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SYS(1)
        BY VALUE N-PTS BY VALUE NO-SCALE
        BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE RM-UNCERTAIN-FIT-STATS RETURNING ST
    MOVE "fit_line_weighted with a negative uncertainty" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE PB(1) TO A-VAL
    MOVE 0.0 TO B-VAL
    MOVE "failed fit writes nothing" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    MOVE SAVED-SD TO SYS(1)
    *> A work area that is too small gives status 16.
    MOVE RM-UNCERTAIN-FIT-WORK-TOO-SMALL TO WANT-STATUS
    CALL "rm_uncertain_fit_polynomial" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SYS(1)
        BY VALUE N-PTS BY VALUE DEGREE-ONE BY VALUE NO-SCALE
        BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE WORK(1) BY VALUE N-ZERO
        BY REFERENCE RM-UNCERTAIN-FIT-STATS RETURNING ST
    MOVE "fit_polynomial with no work area" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_fit_linear_model" USING
        BY REFERENCE DES(1) BY VALUE N-TWO
        BY REFERENCE YS(1) BY REFERENCE SYS(1)
        BY VALUE N-PTS BY VALUE NO-SCALE
        BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE WORK(1) BY VALUE N-ZERO
        BY REFERENCE RM-UNCERTAIN-FIT-STATS RETURNING ST
    MOVE "fit_linear_model with no work area" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_fit_gls" USING
        BY REFERENCE DES(1) BY VALUE N-TWO
        BY REFERENCE YS(1) BY REFERENCE COVY(1)
        BY VALUE N-PTS BY VALUE NO-SCALE
        BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE WORK(1) BY VALUE N-ZERO
        BY REFERENCE RM-UNCERTAIN-FIT-STATS RETURNING ST
    MOVE "fit_gls with no work area" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    *> Fewer points than parameters give status 11.
    MOVE RM-UNCERTAIN-FIT-TOO-FEW-POINTS TO WANT-STATUS
    CALL "rm_uncertain_fit_line_york" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-ONE
        BY VALUE NO-SCALE BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE RM-UNCERTAIN-FIT-STATS RETURNING ST
    MOVE "fit_line_york with one point" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    *> A null table gives status 5.
    MOVE RM-UNCERTAIN-NULL-POINTER TO WANT-STATUS
    CALL "rm_uncertain_line_predict" USING
        BY VALUE H-NULL BY REFERENCE CA(1) BY VALUE X-AT
        BY REFERENCE A-VAL BY REFERENCE B-VAL RETURNING ST
    MOVE "line_predict with null parameters" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_fit_parameters" USING
        BY VALUE H-NULL BY REFERENCE CA(1) BY VALUE N-TWO
        BY REFERENCE HS(1) RETURNING ST
    MOVE "fit_parameters with null parameters" TO LABEL-TEXT
    PERFORM CHECK-STATUS.

T-SCATTER.
    *> The scatter that gives chi2 per degree of freedom 1: its chi2 is its dof.
    MOVE RM-UNCERTAIN-OK TO WANT-STATUS
    CALL "rm_uncertain_fit_line_scatter" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-PTS
        BY REFERENCE PA(1) BY REFERENCE CA(1)
        BY REFERENCE RM-UNCERTAIN-LINE-SCATTER-FIT RETURNING ST
    MOVE "fit_line_scatter" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE RM-SCATTER-CHI2 TO A-VAL
    MOVE RM-SCATTER-DOF TO B-VAL
    MOVE "fit_line_scatter chi2 is the degrees of freedom" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    *> line_chi2 of the fitted line and scatter is the chi2 that the fit gave.
    CALL "rm_uncertain_line_chi2" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-PTS
        BY REFERENCE PA(1) BY VALUE RM-SCATTER-INTRINSIC-SD
        BY REFERENCE A-VAL RETURNING ST
    MOVE "line_chi2" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE RM-SCATTER-CHI2 TO B-VAL
    PERFORM CHECK-NEAR
    *> The scatter for a target equal to that chi2 is the same scatter.
    MOVE RM-SCATTER-INTRINSIC-SD TO SAVED-SD
    MOVE RM-SCATTER-CHI2 TO C-VAL
    CALL "rm_uncertain_line_scatter_at_chi2" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-PTS
        BY VALUE C-VAL BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE RM-UNCERTAIN-LINE-SCATTER-FIT RETURNING ST
    MOVE "line_scatter_at_chi2" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE RM-SCATTER-INTRINSIC-SD TO A-VAL
    MOVE SAVED-SD TO B-VAL
    MOVE "line_scatter_at_chi2 scatter" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    *> Maximum likelihood: its log likelihood is line_ln_likelihood at its own line and scatter.
    CALL "rm_uncertain_fit_line_scatter_ml" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-PTS
        BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE RM-UNCERTAIN-LINE-SCATTER-ML-FIT RETURNING ST
    MOVE "fit_line_scatter_ml" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_line_ln_likelihood" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-PTS
        BY REFERENCE PB(1) BY VALUE RM-ML-INTRINSIC-SD
        BY REFERENCE A-VAL RETURNING ST
    MOVE "line_ln_likelihood" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE RM-ML-LN-LIKELIHOOD TO B-VAL
    MOVE 0.0001 TO TOL
    PERFORM CHECK-NEAR
    COMPUTE B-VAL = RM-ML-INTRINSIC-SD * RM-ML-INTRINSIC-SD
    MOVE RM-ML-INTRINSIC-VARIANCE TO A-VAL
    MOVE "fit_line_scatter_ml variance is sd squared" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    MOVE 0.000001 TO TOL
    *> A negative scatter is an invalid input.
    MOVE RM-UNCERTAIN-FIT-INVALID-UNCERTAINTY TO WANT-STATUS
    MOVE -1.0 TO SAVED-SD
    CALL "rm_uncertain_line_chi2" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-PTS
        BY REFERENCE PA(1) BY VALUE SAVED-SD
        BY REFERENCE A-VAL RETURNING ST
    MOVE "line_chi2 with a negative scatter" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_line_ln_likelihood" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-PTS
        BY REFERENCE PA(1) BY VALUE SAVED-SD
        BY REFERENCE A-VAL RETURNING ST
    MOVE "line_ln_likelihood with a negative scatter" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE RM-UNCERTAIN-FIT-TOO-FEW-POINTS TO WANT-STATUS
    CALL "rm_uncertain_fit_line_scatter" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-ONE
        BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE RM-UNCERTAIN-LINE-SCATTER-FIT RETURNING ST
    MOVE "fit_line_scatter with one point" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_fit_line_scatter_ml" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-ONE
        BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE RM-UNCERTAIN-LINE-SCATTER-ML-FIT RETURNING ST
    MOVE "fit_line_scatter_ml with one point" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_line_scatter_at_chi2" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-ONE
        BY VALUE C-VAL BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE RM-UNCERTAIN-LINE-SCATTER-FIT RETURNING ST
    MOVE "line_scatter_at_chi2 with one point" TO LABEL-TEXT
    PERFORM CHECK-STATUS.

T-BCES.
    *> The mean of x in the statistics is the mean of the input. The four estimators all work.
    COMPUTE B-VAL = 0.0
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 6
        COMPUTE B-VAL = B-VAL + XS(IDX) / 6.0
    END-PERFORM
    MOVE RM-UNCERTAIN-OK TO WANT-STATUS
    PERFORM VARYING LINE-KIND FROM 0 BY 1 UNTIL LINE-KIND > 3
        CALL "rm_uncertain_fit_line_bces" USING
            BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
            BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-PTS
            BY VALUE LINE-KIND BY REFERENCE PB(1) BY REFERENCE CB(1)
            BY REFERENCE RM-UNCERTAIN-BCES-STATS RETURNING ST
        MOVE "fit_line_bces for each line kind" TO LABEL-TEXT
        PERFORM CHECK-STATUS
        MOVE RM-BCES-MEAN-X TO A-VAL
        MOVE "fit_line_bces mean of x" TO LABEL-TEXT
        PERFORM CHECK-NEAR
    END-PERFORM
    *> Line kind 4 does not exist: status 2.
    MOVE RM-UNCERTAIN-DIMENSION-MISMATCH TO WANT-STATUS
    MOVE 4 TO LINE-KIND
    CALL "rm_uncertain_fit_line_bces" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE N-PTS
        BY VALUE LINE-KIND BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE RM-UNCERTAIN-BCES-STATS RETURNING ST
    MOVE "fit_line_bces with line kind 4" TO LABEL-TEXT
    PERFORM CHECK-STATUS.

T-BAYES.
    *> A short sampler run. The sample count of the result is the count that was asked for.
    MOVE 2 TO RM-BAYES-COMPONENTS
    MOVE 200 TO RM-BAYES-BURN-IN
    MOVE 100 TO RM-BAYES-SAMPLES
    MOVE 1 TO RM-BAYES-THIN
    MOVE 7 TO RM-BAYES-SEED
    CALL "rm_uncertain_line_bayes_work_len" USING
        BY VALUE N-PTS BY VALUE RM-BAYES-COMPONENTS
        BY REFERENCE NEEDED RETURNING ST
    MOVE RM-UNCERTAIN-OK TO WANT-STATUS
    MOVE "line_bayes_work_len" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    *> The size is 4 n + 7 components doubles.
    COMPUTE WANT-NEEDED = 4 * 6 + 7 * 2
    ADD 1 TO CHECKS
    IF NEEDED NOT = WANT-NEEDED
        DISPLAY "FAIL line_bayes_work_len value"
        ADD 1 TO FAILS
    END-IF
    CALL "rm_uncertain_fit_line_bayes" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE H-NULL
        BY VALUE N-PTS BY REFERENCE RM-UNCERTAIN-LINE-BAYES-OPTIONS
        BY REFERENCE WORK(1) BY VALUE NEEDED
        BY VALUE H-NULL BY VALUE N-ZERO
        BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE RM-UNCERTAIN-LINE-BAYES-FIT RETURNING ST
    MOVE "fit_line_bayes" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE RM-BAYES-OUT-SAMPLES TO A-VAL
    MOVE RM-BAYES-SAMPLES TO B-VAL
    MOVE "fit_line_bayes sample count" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    *> A work area that is too small gives status 16.
    MOVE RM-UNCERTAIN-FIT-WORK-TOO-SMALL TO WANT-STATUS
    CALL "rm_uncertain_fit_line_bayes" USING
        BY REFERENCE XS(1) BY REFERENCE YS(1) BY REFERENCE SXS(1)
        BY REFERENCE SYS(1) BY VALUE H-NULL BY VALUE H-NULL
        BY VALUE N-PTS BY REFERENCE RM-UNCERTAIN-LINE-BAYES-OPTIONS
        BY REFERENCE WORK(1) BY VALUE N-ZERO
        BY VALUE H-NULL BY VALUE N-ZERO
        BY REFERENCE PB(1) BY REFERENCE CB(1)
        BY REFERENCE RM-UNCERTAIN-LINE-BAYES-FIT RETURNING ST
    MOVE "fit_line_bayes with no work area" TO LABEL-TEXT
    PERFORM CHECK-STATUS.

T-MEAN.
    MOVE RM-UNCERTAIN-OK TO WANT-STATUS
    CALL "rm_uncertain_weighted_mean" USING
        BY REFERENCE VALS(1) BY REFERENCE US(1) BY VALUE N-FOUR
        BY REFERENCE RM-UNCERTAIN-COMBINE-RESULT RETURNING ST
    MOVE "weighted_mean" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE RM-COMBINE-MEAN TO SAVED-SD
    MOVE RM-COMBINE-U-INTERNAL TO C-VAL
    CALL "rm_uncertain_weighted_mean_scaled" USING
        BY REFERENCE VALS(1) BY REFERENCE US(1) BY VALUE N-FOUR
        BY REFERENCE RM-UNCERTAIN-COMBINE-RESULT RETURNING ST
    MOVE "weighted_mean_scaled" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE RM-COMBINE-MEAN TO A-VAL
    MOVE SAVED-SD TO B-VAL
    MOVE "weighted_mean_scaled has the same mean" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    MOVE RM-COMBINE-U-INTERNAL TO A-VAL
    MOVE C-VAL TO B-VAL
    MOVE "weighted_mean_scaled has the same u_internal" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    *> The scaled uncertainty is never smaller than the internal one.
    ADD 1 TO CHECKS
    IF RM-COMBINE-U-EXTERNAL < RM-COMBINE-U-INTERNAL
        DISPLAY "FAIL weighted_mean_scaled u_external"
        ADD 1 TO FAILS
    END-IF
    *> The covariance form with a diagonal matrix is the same mean.
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 16
        MOVE 0.0 TO COVM(IDX)
    END-PERFORM
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 4
        COMPUTE COVM(4 * (IDX - 1) + IDX) = US(IDX) * US(IDX)
    END-PERFORM
    CALL "rm_uncertain_combine_work_len" USING
        BY VALUE N-FOUR BY REFERENCE NEEDED RETURNING ST
    MOVE "combine_work_len" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    COMPUTE WANT-NEEDED = 4 * 4 + 2 * 4
    ADD 1 TO CHECKS
    IF NEEDED NOT = WANT-NEEDED
        DISPLAY "FAIL combine_work_len value"
        ADD 1 TO FAILS
    END-IF
    CALL "rm_uncertain_weighted_mean_correlated" USING
        BY REFERENCE VALS(1) BY REFERENCE COVM(1) BY VALUE N-FOUR
        BY REFERENCE WORK(1) BY VALUE NEEDED
        BY REFERENCE RM-UNCERTAIN-COMBINE-RESULT RETURNING ST
    MOVE "weighted_mean_correlated" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE RM-COMBINE-MEAN TO A-VAL
    MOVE SAVED-SD TO B-VAL
    MOVE "weighted_mean_correlated has the same mean" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    MOVE RM-COMBINE-U-INTERNAL TO A-VAL
    MOVE C-VAL TO B-VAL
    MOVE "weighted_mean_correlated has the same u_internal" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    *> The weights sum to 1 and follow 1 / u squared.
    CALL "rm_uncertain_weights_of_mean" USING
        BY REFERENCE US(1) BY VALUE N-FOUR BY REFERENCE WTS(1) RETURNING ST
    MOVE "weights_of_mean" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE 0.0 TO SUM-VAL
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 4
        COMPUTE SUM-VAL = SUM-VAL + WTS(IDX)
    END-PERFORM
    MOVE SUM-VAL TO A-VAL
    MOVE 1.0 TO B-VAL
    MOVE "weights_of_mean sum to one" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    MOVE 0.0 TO SUM-VAL
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 4
        COMPUTE SUM-VAL = SUM-VAL + 1.0 / (US(IDX) * US(IDX))
    END-PERFORM
    COMPUTE A-VAL = WTS(2)
    COMPUTE B-VAL = (1.0 / (US(2) * US(2))) / SUM-VAL
    MOVE "weights_of_mean follow 1 / u squared" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    *> A value agrees with itself. A value 100 deviations away does not.
    CALL "rm_uncertain_agrees_within" USING
        BY VALUE VALS(1) BY VALUE US(1) BY VALUE VALS(1) BY VALUE US(1)
        BY VALUE NO-CORR BY VALUE ONE-K BY REFERENCE AGREES RETURNING ST
    MOVE "agrees_within with itself" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    ADD 1 TO CHECKS
    IF AGREES NOT = 1
        DISPLAY "FAIL agrees_within with itself gives " AGREES
        ADD 1 TO FAILS
    END-IF
    COMPUTE A-VAL = VALS(1) + 100.0 * US(1)
    CALL "rm_uncertain_agrees_within" USING
        BY VALUE VALS(1) BY VALUE US(1) BY VALUE A-VAL BY VALUE US(1)
        BY VALUE NO-CORR BY VALUE ONE-K BY REFERENCE AGREES RETURNING ST
    MOVE "agrees_within far apart" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    ADD 1 TO CHECKS
    IF AGREES NOT = 0
        DISPLAY "FAIL agrees_within far apart gives " AGREES
        ADD 1 TO FAILS
    END-IF
    *> The handle form: the same mean as the table form.
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 4
        CALL "rm_uncertain_new" USING
            BY VALUE VALS(IDX) BY VALUE US(IDX) BY REFERENCE HS(IDX)
            RETURNING ST
    END-PERFORM
    CALL "rm_uncertain_weighted_mean_of" USING
        BY REFERENCE HS(1) BY VALUE N-FOUR BY REFERENCE H-OUT
        BY REFERENCE RM-UNCERTAIN-COMBINE-RESULT RETURNING ST
    MOVE "weighted_mean_of" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_nominal" USING
        BY VALUE H-OUT BY REFERENCE A-VAL RETURNING ST
    MOVE SAVED-SD TO B-VAL
    MOVE "weighted_mean_of nominal is the mean" TO LABEL-TEXT
    PERFORM CHECK-NEAR
    CALL "rm_uncertain_free" USING BY VALUE H-OUT
    *> Invalid input: a null table gives status 5.
    MOVE RM-UNCERTAIN-NULL-POINTER TO WANT-STATUS
    CALL "rm_uncertain_weighted_mean_of" USING
        BY VALUE H-NULL BY VALUE N-FOUR BY REFERENCE H-OUT
        BY REFERENCE RM-UNCERTAIN-COMBINE-RESULT RETURNING ST
    MOVE "weighted_mean_of with a null table" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 4
        CALL "rm_uncertain_free" USING BY VALUE HS(IDX)
    END-PERFORM.

T-MEAN-ERRORS.
    *> No inputs give status 22.
    MOVE RM-UNCERTAIN-COMBINE-EMPTY TO WANT-STATUS
    CALL "rm_uncertain_weighted_mean_scaled" USING
        BY REFERENCE VALS(1) BY REFERENCE US(1) BY VALUE N-ZERO
        BY REFERENCE RM-UNCERTAIN-COMBINE-RESULT RETURNING ST
    MOVE "weighted_mean_scaled with no input" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_weights_of_mean" USING
        BY REFERENCE US(1) BY VALUE N-ZERO BY REFERENCE WTS(1) RETURNING ST
    MOVE "weights_of_mean with no input" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    *> A zero uncertainty gives status 24.
    MOVE RM-UNCERTAIN-COMBINE-INVALID-UNCERTAINTY TO WANT-STATUS
    MOVE 0.0 TO SAVED-SD
    MOVE US(1) TO C-VAL
    MOVE SAVED-SD TO US(1)
    CALL "rm_uncertain_weights_of_mean" USING
        BY REFERENCE US(1) BY VALUE N-FOUR BY REFERENCE WTS(1) RETURNING ST
    MOVE "weights_of_mean with a zero uncertainty" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_weighted_mean_scaled" USING
        BY REFERENCE VALS(1) BY REFERENCE US(1) BY VALUE N-FOUR
        BY REFERENCE RM-UNCERTAIN-COMBINE-RESULT RETURNING ST
    MOVE "weighted_mean_scaled with a zero uncertainty" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    MOVE C-VAL TO US(1)
    *> A work area that is too small gives status 26.
    MOVE RM-UNCERTAIN-COMBINE-WORK-TOO-SMALL TO WANT-STATUS
    CALL "rm_uncertain_weighted_mean_correlated" USING
        BY REFERENCE VALS(1) BY REFERENCE COVM(1) BY VALUE N-FOUR
        BY REFERENCE WORK(1) BY VALUE N-ZERO
        BY REFERENCE RM-UNCERTAIN-COMBINE-RESULT RETURNING ST
    MOVE "weighted_mean_correlated with no work area" TO LABEL-TEXT
    PERFORM CHECK-STATUS
    *> A negative uncertainty is an invalid input: status 24.
    MOVE RM-UNCERTAIN-COMBINE-INVALID-UNCERTAINTY TO WANT-STATUS
    MOVE -1.0 TO A-VAL
    CALL "rm_uncertain_agrees_within" USING
        BY VALUE VALS(1) BY VALUE A-VAL BY VALUE VALS(1) BY VALUE US(1)
        BY VALUE NO-CORR BY VALUE ONE-K BY REFERENCE AGREES RETURNING ST
    MOVE "agrees_within with a negative uncertainty" TO LABEL-TEXT
    PERFORM CHECK-STATUS.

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
    IF D-1 > TOL
        DISPLAY "FAIL " LABEL-TEXT " got " A-VAL " want " B-VAL
        ADD 1 TO FAILS
    END-IF.
