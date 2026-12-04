function result = exp_m1(x)
% EXP_M1 Call the C library exp_m1 operation.
% Usage: result = ricemath.uncertain.exp_m1(x).
%   x: opaque handle ID (unitless).
% Output: double array; constructors and operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('exp_m1', x);
end
