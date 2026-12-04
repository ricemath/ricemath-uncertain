function result = powi(x, exponent)
% POWI Call the C library powi operation.
% Usage: result = ricemath.uncertain.powi(x, exponent).
%   x: opaque handle ID (unitless).
%   exponent: real array (caller units; angles in radians).
% Output: double array; constructors and operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('powi', x, exponent);
end
