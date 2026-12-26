Feature: Ratio interval in Ada (ada/src/ricemath_uncertain-numbers-ratio.ads, tested in ada/tests/ratio_checks.adb)

  Scenario: Replay of the oracle rows
    Given each oracle row of the ratio interval
    When it is replayed in Ada
    Then the kind is equal and the limits agree within the tolerance

  Scenario: Kinds Outside and Unlimited
    Given an interval of the kind Outside or Unlimited
    When a user reads the Ada result
    Then the kind is visible and no limit looks like a bounded range

  Scenario: Absent limit
    Given a limit that does not exist
    When the Ada result is read
    Then the limit is in the documented absent form and is not a usable number

  Scenario: Shared input
    Given two uncertain values of Ada with a shared input
    When the ratio interval is called on them
    Then the correlation of the shared input is used and the result matches the oracle row

  Scenario: Ada user page
    Given the Ada user page
    When it is read
    Then it shows the ratio interval call and one sentence that fractions are two exact numbers divided
