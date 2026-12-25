function varargout = agrees_within(a, u_a, b, u_b, correlation, k)
% AGREES_WITHIN Call the C library agrees_within operation.
% Usage: [result, err] = ricemath.uncertain.agrees_within(a, u_a, b, u_b, correlation, k).
% With one output a C status throws; with two, err holds the status, no throw.
%   a: real array (caller units; angles in radians).
%   u_a: real array (caller units; angles in radians).
%   b: real array (caller units; angles in radians).
%   u_b: real array (caller units; angles in radians).
%   correlation: real array (caller units; angles in radians).
%   k: real array (caller units; angles in radians).
% Output: double array; value operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('agrees_within', a, u_a, b, u_b, correlation, k);
end
