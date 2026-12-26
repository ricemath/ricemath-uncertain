Feature: Ratio interval in Excel (excel/src/ratio.ts, tested in excel/tests/ratio.test.ts)

  Scenario: Replay of the oracle rows
    Given each oracle row of the ratio interval
    When it is replayed in Excel
    Then the kind is equal and the limits agree within the tolerance

  Scenario: Kinds Outside and Unlimited
    Given an interval of the kind Outside or Unlimited
    When a user reads the Excel result
    Then the kind is visible and no limit looks like a bounded range

  Scenario: Absent limit
    Given a limit that does not exist
    When the Excel result is read
    Then the limit is empty text and is not a usable number

  Scenario: Shared input
    Given two uncertain values of Excel with a shared input
    When the ratio interval is called on them
    Then the correlation of the shared input is used and the result matches the oracle row

  Scenario: Excel user page
    Given the Excel user page
    When it is read
    Then it shows the ratio interval call and one sentence that fractions are two exact numbers divided
