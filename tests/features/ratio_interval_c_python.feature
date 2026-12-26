Feature: The ratio interval in C and Python
  Scenario: C replays the oracle rows
    Given the ratio interval acceptance targets
    When the C ratio interval tests run
    Then the C tests pass

  Scenario: both Python forms replay the oracle rows
    Given the ratio interval acceptance targets
    When the Python ratio interval tests run
    Then the Python tests pass

  Scenario: an absent limit is not a usable number
    Given the ratio interval acceptance targets
    When the C ratio interval tests run
    Then the C tests pass

  Scenario: shared inputs set the correlation
    Given the ratio interval acceptance targets
    When the Python ratio interval tests run
    Then the Python tests pass

  Scenario: a fraction is exact
    Given the ratio interval acceptance targets
    When the Python ratio interval tests run
    Then the Python tests pass
