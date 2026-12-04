function result = monte_carlo(inputs, f, samples, seed)
% MONTE_CARLO Call the C library monte_carlo operation.
% Usage: result = ricemath.uncertain.monte_carlo(inputs, f, samples, seed).
% Slice inputs: full real vectors; covariance is flattened row-major.
% Output: column [mean; std_dev; low; high; samples]; f receives a column vector; seed accepts uint64.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('monte_carlo', inputs, f, samples, seed);
end
