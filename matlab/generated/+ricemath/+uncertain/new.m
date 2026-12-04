function result = new(nominal, std_dev)
% NEW Call the C library new operation.
% Usage: result = ricemath.uncertain.new(nominal, std_dev).
%   nominal: real array (caller units; angles in radians).
%   std_dev: real array (caller units; angles in radians).
% Output: double array; constructors and operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('new', nominal, std_dev);
end
