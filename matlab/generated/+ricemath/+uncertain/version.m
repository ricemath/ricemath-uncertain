function varargout = version()
% VERSION Call the C library version operation.
% Usage: [result, err] = ricemath.uncertain.version().
% With one output a C status throws; with two, err holds the status, no throw.
% Output: text.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('version');
end
