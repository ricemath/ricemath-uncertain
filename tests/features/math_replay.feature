Feature: Math functions use independent oracles and a portable scalar boundary
  Scenario: Math routes replay successfully
    Given the Rust math acceptance targets
    When the Rust math replay runs
    Then both routes pass their header tolerances

  Scenario: Scalar math stays in its module
    Given the Rust math acceptance targets
    When the Rust scalar boundary check runs
    Then the scalar boundary check passes

  Scenario: Core mutation boundaries remain observable
    Given the Rust math acceptance targets
    When the Rust core mutation regressions run
    Then the core mutation regressions pass
