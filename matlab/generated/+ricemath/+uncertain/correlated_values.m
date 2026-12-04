function result = correlated_values(nominals, cov)
% CORRELATED_VALUES Call the C library correlated_values operation.
% Usage: result = ricemath.uncertain.correlated_values(nominals, cov).
% Slice inputs: full real vectors; covariance is flattened row-major.
% Output: column vector; covariance entries are row-major, handles are owned.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('correlated_values', nominals, cov);
end
