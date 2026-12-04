function result = version()
% VERSION Call the C library version operation.
% Usage: result = ricemath.uncertain.version().
% Output: text.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('version');
end
