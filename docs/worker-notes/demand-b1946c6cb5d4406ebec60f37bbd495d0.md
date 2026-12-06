I will inspect the repository rules and the named math functions.
I will add focused tests for observable mutant differences and document equivalent cases.
I will inspect timeout loops without changing production code, then run focused tests and the project gate.
The five comparison mutants have masking guards; existing mc-only unit tests already cover Box-Muller. Started the default mutation audit with two workers to obey repository build limits; next add boundary and independent transform checks.
