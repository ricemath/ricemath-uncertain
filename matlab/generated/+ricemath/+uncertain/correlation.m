function result = correlation(a, b)
% CORRELATION Call the C library correlation operation.
% Usage: result = ricemath.uncertain.correlation(a, b).
%   a: opaque handle ID (unitless).
%   b: opaque handle ID (unitless).
% Output: double array; constructors and operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('correlation', a, b);
end
