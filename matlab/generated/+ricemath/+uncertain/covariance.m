function result = covariance(a, b)
% COVARIANCE Call the C library covariance operation.
% Usage: result = ricemath.uncertain.covariance(a, b).
%   a: opaque handle ID (unitless).
%   b: opaque handle ID (unitless).
% Output: double array; constructors and operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('covariance', a, b);
end
