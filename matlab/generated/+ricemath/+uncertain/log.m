function varargout = log(x, base)
% LOG Call the C library log operation.
% Usage: [result, err] = ricemath.uncertain.log(x, base).
% With one output a C status throws; with two, err holds the status, no throw.
%   x: opaque handle ID (unitless).
%   base: real array (caller units; angles in radians).
% Output: double array; value operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('log', x, base);
end
