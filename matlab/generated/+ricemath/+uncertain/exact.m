function result = exact(value)
% EXACT Call the C library exact operation.
% Usage: result = ricemath.uncertain.exact(value).
%   value: real array (caller units; angles in radians).
% Output: double array; constructors and operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('exact', value);
end
