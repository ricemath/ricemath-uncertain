function result = derivative(value, input)
% DERIVATIVE Call the C library derivative operation.
% Usage: result = ricemath.uncertain.derivative(value, input).
%   value: opaque handle ID (unitless).
%   input: opaque handle ID (unitless).
% Output: double array; constructors and operations return owned handle IDs.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_uncertain_call('derivative', value, input);
end
