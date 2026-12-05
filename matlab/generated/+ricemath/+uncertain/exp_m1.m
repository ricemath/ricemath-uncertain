function varargout = exp_m1(x)
% EXP_M1 Call the C library exp_m1 operation.
% Usage: [result, err] = ricemath.uncertain.exp_m1(x).
% With one output a C status throws; with two, err holds the status, no throw.
%   x: opaque handle ID (unitless).
% Output: double array; value operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('exp_m1', x);
end
