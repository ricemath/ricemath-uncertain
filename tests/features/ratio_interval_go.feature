Feature: Ratio interval and exact fraction input in Go (go/ratio.go, tested in go/ratio_test.go)

  Scenario: Replay of the oracle rows
    Given each oracle row of the ratio interval
    When it is replayed in Go
    Then the kind is equal and the limits agree within the tolerance

  Scenario: Kinds Outside and Unlimited
    Given an interval of the kind Outside or Unlimited
    When a user reads the Go result
    Then the kind is visible and no limit looks like a bounded range

  Scenario: Absent limit
    Given a limit that does not exist
    When the Go result is read
    Then the limit is NaN and HasLower, HasUpper, HasAtMost or HasAtLeast is false

  Scenario: Exact fraction
    Given big.NewRat(1, 3) in Go
    When it is multiplied with a measured value
    Then the fraction adds no uncertainty

  Scenario: Shared input
    Given two uncertain values of Go with a shared input
    When the ratio interval is called on them
    Then the correlation of the shared input is used and the result matches the oracle row
