Feature: Bounded route X oracle comparisons
  Scenario: Header and skips describe the closed replay contract
    Given the committed math oracle routes
    When the route X metadata is inspected
    Then the version and tight tolerances are valid
    And every skip is justified and exceptional rows obey their cap

  Scenario: Route O passes the route X replay contract
    Given the committed math oracle routes
    When route O is replayed as the actual implementation
    Then every compared component passes its function tolerance
    And gamma case 2414 skips its inaccurate partial and deviation

  Scenario: Unexplained candidates fail without writing a fixture
    Given the committed math oracle routes
    When a copied nominal is changed without an applicable rule
    Then generation exits one and names the case component and values

  Scenario: Bounds and protected nominal components are enforced
    Given the committed math oracle routes
    When the derivative rule boundaries are checked
    Then the inclusive bounds pass and larger errors have no rule

  Scenario: Exceptional row cap rejects excess skips
    Given the committed math oracle routes
    When more than ten percent of copied rows need exceptional skips
    Then generation rejects the function

  Scenario: The report audits every skipped component
    Given the committed math oracle routes
    When the generated report is read
    Then the replay contract and each reason with both values are present
