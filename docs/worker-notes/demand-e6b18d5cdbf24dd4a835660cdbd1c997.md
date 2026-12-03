Implement the authorized Perl error classes, fixture helper, and uncertain API port.
Read the plan, Rust implementation and existing tests to preserve behavior and tolerances.
Write Perl replay tests first, then implement only the named Perl files.
Run focused Perl tests and the repository gate; leave git writes to the launcher.
Tests written first and fail on missing Fixture module as expected; port now follows Rust covariance and Cholesky operation order with core POSIX special functions.
Focused replay now passes 407 cases (757 assertions) across both oracle routes and Rust matrix cases; fixing lint findings and expanding boundary and helper coverage next.
Full gate is running; Perl lint passes after typed-error inheritance and explicit argument fixes. Tightened symmetry error precedence and added singular, scaled, NaN and reader checks.
Perl suite passes 411 replay rows; added Gram-matrix, opposite-slope and exact Cholesky tolerance boundary checks. Gate has passed initial lint and Rust core tests and continues through platform configurations.
