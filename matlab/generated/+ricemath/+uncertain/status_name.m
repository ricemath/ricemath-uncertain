function result = status_name(status)
% STATUS_NAME Call the C library status_name operation.
% Usage: result = ricemath.uncertain.status_name(status).
%   status: real array (caller units; angles in radians).
% Output: text.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('status_name', status);
end
