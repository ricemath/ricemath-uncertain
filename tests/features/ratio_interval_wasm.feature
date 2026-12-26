Feature: Ratio interval in JavaScript (wasm/js/uncertain.js, tested in wasm/tests/ratio.mjs)

  Scenario: Replay of the oracle rows
    Given each oracle row of the ratio interval
    When it is replayed in JavaScript
    Then the kind is equal and the limits agree within the tolerance

  Scenario: Kinds Outside and Unlimited
    Given an interval of the kind Outside or Unlimited
    When a user reads the JavaScript result
    Then the kind is visible and no limit looks like a bounded range

  Scenario: Absent limit
    Given a limit that does not exist
    When the JavaScript result is read
    Then the limit is null and is not a usable number

  Scenario: Shared input
    Given two uncertain values of JavaScript with a shared input
    When the ratio interval is called on them
    Then the correlation of the shared input is used and the result matches the oracle row

  Scenario: JavaScript user page
    Given the JavaScript user page
    When it is read
    Then it shows the ratio interval call and one sentence that fractions are two exact numbers divided
