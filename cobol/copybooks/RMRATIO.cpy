      *> Result records of the ratio interval of ricemath_uncertain.h (free format).
      *> double: COMP-2.  int32_t: BINARY-LONG.  Pass RM-UNCERTAIN-RATIO-RESULT BY REFERENCE.
      *> rm_uncertain_ratio_result: the C struct has 4 bytes of padding after the kind.
       01  RM-UNCERTAIN-RATIO-RESULT.
           05  RM-RATIO-KIND                    BINARY-LONG.
           05  FILLER                           BINARY-LONG.
           05  RM-RATIO-LOW                     COMP-2.
           05  RM-RATIO-HIGH                    COMP-2.
      *> Values of RM-RATIO-KIND (same numbers as the C header).
       01  RM-UNCERTAIN-RATIO-BOUNDED           BINARY-LONG VALUE 0.
       01  RM-UNCERTAIN-RATIO-OUTSIDE           BINARY-LONG VALUE 1.
       01  RM-UNCERTAIN-RATIO-AT-MOST           BINARY-LONG VALUE 2.
       01  RM-UNCERTAIN-RATIO-AT-LEAST          BINARY-LONG VALUE 3.
       01  RM-UNCERTAIN-RATIO-UNLIMITED         BINARY-LONG VALUE 4.
      *> The C library gives NaN in a limit that does not exist. COBOL has no NaN test, so a
      *> program copies each limit into this view, one flag for each limit.
      *> A flag of "N" means the limit does not exist: the number next to it is 0 and is NOT a
      *> limit. Read RM-VIEW-LOW only when RM-VIEW-LOW-PRESENT is "Y", and RM-VIEW-HIGH only when
      *> RM-VIEW-HIGH-PRESENT is "Y".
       01  RM-RATIO-VIEW.
           05  RM-VIEW-LOW-PRESENT              PIC X.
           05  RM-VIEW-LOW                      COMP-2.
           05  RM-VIEW-HIGH-PRESENT             PIC X.
           05  RM-VIEW-HIGH                     COMP-2.
