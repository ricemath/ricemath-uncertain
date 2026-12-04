function result = pow(a, b)
% POW Call the C library pow operation.
% Usage: result = ricemath.uncertain.pow(a, b).
%   a: opaque handle ID (unitless).
%   b: opaque handle ID (unitless).
% Output: double array; constructors and operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('pow', a, b);
end
