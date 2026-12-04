function result = tanh(x)
% TANH Call the C library tanh operation.
% Usage: result = ricemath.uncertain.tanh(x).
%   x: opaque handle ID (unitless).
% Output: double array; constructors and operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('tanh', x);
end
