function varargout = monte_carlo(inputs, f, samples, seed)
% MONTE_CARLO Call the C library monte_carlo operation.
% Usage: [result, err] = ricemath.uncertain.monte_carlo(inputs, f, samples, seed).
% With one output a C status throws; with two, err holds the status, no throw.
% Slice inputs: full real vectors; covariance is flattened row-major.
% Output: column [mean; std_dev; low; high; samples]; f receives a column vector; seed accepts uint64.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('monte_carlo', inputs, f, samples, seed);
end
