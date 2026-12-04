function varargout = correlated_values(nominals, cov)
% CORRELATED_VALUES Call the C library correlated_values operation.
% Usage: [result, err] = ricemath.uncertain.correlated_values(nominals, cov).
% With one output a C status throws; with two, err holds the status, no throw.
% Slice inputs: full real vectors; covariance is flattened row-major.
% Output: column vector; covariance entries are row-major, handles are owned.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('correlated_values', nominals, cov);
end
