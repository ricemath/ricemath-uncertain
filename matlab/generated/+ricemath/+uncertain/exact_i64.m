function varargout = exact_i64(value)
% EXACT_I64 Call the C library exact_i64 operation.
% Usage: [result, err] = ricemath.uncertain.exact_i64(value).
% With one output a C status throws; with two, err holds the status, no throw.
%   value: real array (caller units; angles in radians).
% Output: double array; value operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('exact_i64', value);
end
