      *> Types of ricemath_uncertain.h (free format).
      *> rm_uncertain *   : USAGE POINTER (a handle).
      *> double           : USAGE COMP-2.   float: USAGE COMP-1.
      *> int32_t          : BINARY-LONG.    uint64_t: BINARY-DOUBLE UNSIGNED.
      *> int64_t          : BINARY-DOUBLE.  size_t (64 bit): BINARY-C-LONG UNSIGNED.
      *> rm_uncertain_mc_fn: USAGE PROGRAM-POINTER (see README).
      *> Struct rm_uncertain_mc_result, passed BY REFERENCE:
       01  RM-UNCERTAIN-MC-RESULT.
           05  RM-MC-MEAN                       COMP-2.
           05  RM-MC-STD-DEV                    COMP-2.
           05  RM-MC-LOW                        COMP-2.
           05  RM-MC-HIGH                       COMP-2.
           05  RM-MC-SAMPLES                    BINARY-C-LONG UNSIGNED.
