function result = covariance_matrix(values)
% COVARIANCE_MATRIX Call the C library covariance_matrix operation.
% Usage: result = ricemath.uncertain.covariance_matrix(values).
% Slice inputs: full real vectors; covariance is flattened row-major.
% Output: column vector; covariance entries are row-major, handles are owned.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('covariance_matrix', values);
end
