function varargout = status_name(status)
% STATUS_NAME Call the C library status_name operation.
% Usage: [result, err] = ricemath.uncertain.status_name(status).
% With one output a C status throws; with two, err holds the status, no throw.
%   status: real array (caller units; angles in radians).
% Output: text.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('status_name', status);
end
