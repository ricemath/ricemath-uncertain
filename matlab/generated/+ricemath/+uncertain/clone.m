function result = clone(x)
% CLONE Call the C library clone operation.
% Usage: result = ricemath.uncertain.clone(x).
%   x: opaque handle ID (unitless).
% Output: double array; constructors and operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('clone', x);
end
