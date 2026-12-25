      *> Result records of the fit and weighted-mean functions of ricemath_uncertain.h (free format).
      *> size_t (64 bit): BINARY-C-LONG UNSIGNED.  double: COMP-2.  Pass each record BY REFERENCE.
      *> Every field is 8 bytes, so the records have no padding, as in the C structs.
      *> rm_uncertain_fit_stats
       01  RM-UNCERTAIN-FIT-STATS.
           05  RM-FIT-CHI2                      COMP-2.
           05  RM-FIT-DOF                       BINARY-C-LONG UNSIGNED.
           05  RM-FIT-SCALE                     COMP-2.
      *> rm_uncertain_combine_result
       01  RM-UNCERTAIN-COMBINE-RESULT.
           05  RM-COMBINE-MEAN                  COMP-2.
           05  RM-COMBINE-U-INTERNAL            COMP-2.
           05  RM-COMBINE-CHI2                  COMP-2.
           05  RM-COMBINE-DOF                   BINARY-C-LONG UNSIGNED.
           05  RM-COMBINE-BIRGE-RATIO           COMP-2.
           05  RM-COMBINE-U-EXTERNAL            COMP-2.
      *> rm_uncertain_bces_stats
       01  RM-UNCERTAIN-BCES-STATS.
           05  RM-BCES-MEAN-X                   COMP-2.
           05  RM-BCES-MEAN-Y                   COMP-2.
           05  RM-BCES-INTRINSIC-VARIANCE       COMP-2.
      *> rm_uncertain_line_scatter_fit
       01  RM-UNCERTAIN-LINE-SCATTER-FIT.
           05  RM-SCATTER-INTRINSIC-SD          COMP-2.
           05  RM-SCATTER-CHI2                  COMP-2.
           05  RM-SCATTER-DOF                   BINARY-C-LONG UNSIGNED.
      *> rm_uncertain_line_scatter_ml_fit
       01  RM-UNCERTAIN-LINE-SCATTER-ML-FIT.
           05  RM-ML-INTRINSIC-SD               COMP-2.
           05  RM-ML-INTRINSIC-VARIANCE         COMP-2.
           05  RM-ML-INTRINSIC-VARIANCE-SD      COMP-2.
           05  RM-ML-LN-LIKELIHOOD              COMP-2.
      *> rm_uncertain_line_bayes_options
       01  RM-UNCERTAIN-LINE-BAYES-OPTIONS.
           05  RM-BAYES-COMPONENTS              BINARY-C-LONG UNSIGNED.
           05  RM-BAYES-BURN-IN                 BINARY-C-LONG UNSIGNED.
           05  RM-BAYES-SAMPLES                 BINARY-C-LONG UNSIGNED.
           05  RM-BAYES-THIN                    BINARY-C-LONG UNSIGNED.
           05  RM-BAYES-SEED                    BINARY-DOUBLE UNSIGNED.
      *> rm_uncertain_line_bayes_fit
       01  RM-UNCERTAIN-LINE-BAYES-FIT.
           05  RM-BAYES-SCATTER-MEAN            COMP-2.
           05  RM-BAYES-SCATTER-SD              COMP-2.
           05  RM-BAYES-OUT-SAMPLES             BINARY-C-LONG UNSIGNED.
