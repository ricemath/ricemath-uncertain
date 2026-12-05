function varargout = new(nominal, std_dev)
% NEW Call the C library new operation.
% Usage: [result, err] = ricemath.uncertain.new(nominal, std_dev).
% With one output a C status throws; with two, err holds the status, no throw.
%   nominal: real array (caller units; angles in radians).
%   std_dev: real array (caller units; angles in radians).
% Output: double array; value operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('new', nominal, std_dev);
end
