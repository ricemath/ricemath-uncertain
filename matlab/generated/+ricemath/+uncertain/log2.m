function result = log2(x)
% LOG2 Call the C library log2 operation.
% Usage: result = ricemath.uncertain.log2(x).
%   x: opaque handle ID (unitless).
% Output: double array; constructors and operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('log2', x);
end
