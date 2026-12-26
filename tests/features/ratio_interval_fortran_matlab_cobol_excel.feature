Feature: The ratio interval in Fortran, MATLAB, COBOL and the Excel XLL

  Scenario Outline: a language replays the oracle rows
    Given the ratio interval acceptance targets
    When the <language> ratio interval test runs
    Then the <language> test passes

    Examples:
      | language |
      | Fortran  |
      | MATLAB   |
      | COBOL    |
      | Excel    |

  Scenario Outline: an absent limit is not a usable number
    Given the ratio interval acceptance targets
    When the <language> ratio interval test runs
    Then the <language> test passes

    Examples:
      | language |
      | Fortran  |
      | MATLAB   |
      | COBOL    |
      | Excel    |

  Scenario Outline: shared inputs set the correlation
    Given the ratio interval acceptance targets
    When the <language> ratio interval test runs
    Then the <language> test passes

    Examples:
      | language |
      | Fortran  |
      | MATLAB   |
      | COBOL    |

  Scenario Outline: the page shows the call and the exact division
    Given the ratio interval acceptance targets
    When the page of <language> is read
    Then the page names the <call> call and says to divide two exact numbers

    Examples:
      | language | call                         |
      | Fortran  | rm_uncertain_ratio_interval  |
      | MATLAB   | ratio_interval               |
      | COBOL    | rm_uncertain_ratio_interval  |
      | Excel    | UNCERTAIN.RATIO_INTERVAL     |

  Scenario Outline: the shared pages cover each language
    Given the ratio interval acceptance targets
    When the shared page <page> is read
    Then the page shows the ratio interval call of each language

    Examples:
      | page                                         |
      | docs/pages/functions.md                      |
      | docs/guide/ratio-of-two-measured-numbers.md  |
