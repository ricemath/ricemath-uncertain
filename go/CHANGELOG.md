# Changelog

All notable changes to this module are in this file.
The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`.

## [0.1.2]

First Go release.

- Independent inputs and exact values: `New`, `Exact`.
- `RatioIntervalCall`, `RatioIntervalOf`, `RatioInterval`: honest limits for a ratio of two measured numbers.
- `ExactRat`: an exact `*big.Rat` input with no uncertainty.
- Arithmetic, covariance and correlation: `Covariance`, `Correlation`, `CovarianceMatrix`.
- Correlated inputs: `CorrelatedValues`.
- Math functions and special functions: `Erf`, `Erfc`, `Gamma`.
- Fixed-size values: `Fixed`, `InputN`, `ExactN`, `CorrelatedN`.
- Monte Carlo check: `MonteCarlo`.
