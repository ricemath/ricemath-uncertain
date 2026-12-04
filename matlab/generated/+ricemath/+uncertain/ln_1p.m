function result = ln_1p(x)
% LN_1P Call the C library ln_1p operation.
% Usage: result = ricemath.uncertain.ln_1p(x).
%   x: opaque handle ID (unitless).
% Output: double array; constructors and operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('ln_1p', x);
end
