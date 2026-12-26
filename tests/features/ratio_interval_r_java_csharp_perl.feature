Feature: The ratio interval in R, Java, C# and Perl

  Scenario Outline: a language replays the oracle rows
    Given the ratio interval acceptance targets
    When the <language> ratio interval test runs
    Then the <language> test passes

    Examples:
      | language |
      | R        |
      | Java     |
      | C#       |
      | Perl     |

  Scenario Outline: an absent limit is not a usable number
    Given the ratio interval acceptance targets
    When the <language> ratio interval test runs
    Then the <language> test passes

    Examples:
      | language |
      | R        |
      | Java     |
      | C#       |
      | Perl     |

  Scenario Outline: shared inputs set the correlation
    Given the ratio interval acceptance targets
    When the <language> ratio interval test runs
    Then the <language> test passes

    Examples:
      | language |
      | R        |
      | Java     |
      | C#       |
      | Perl     |

  Scenario Outline: the page shows the call and the exact division
    Given the ratio interval acceptance targets
    When the page of <language> is read
    Then the page names the <call> call and says to divide two exact numbers

    Examples:
      | language | call                    |
      | R        | ratio_interval          |
      | Java     | ratioInterval           |
      | C#       | RatioInterval           |
      | Perl     | ratio_interval          |
