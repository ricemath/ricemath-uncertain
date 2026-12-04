function varargout = sub(a, b)
% SUB Call the C library sub operation.
% Usage: [result, err] = ricemath.uncertain.sub(a, b).
% With one output a C status throws; with two, err holds the status, no throw.
%   a: opaque handle ID (unitless).
%   b: opaque handle ID (unitless).
% Output: double array; value operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('sub', a, b);
end
