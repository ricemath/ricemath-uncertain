function varargout = format(value, uncertainty, digits, style, exponent, always_sign)
% FORMAT Call the C library format operation.
% Usage: [result, err] = ricemath.uncertain.format(value, uncertainty, digits, style, exponent, always_sign).
% With one output a C status throws; with two, err holds the status, no throw.
%   value, uncertainty: double scalars in caller units.
%   digits: 1..3; style: 0..4; exponent: 0..3; always_sign: 0 or 1.
% Output: UTF-8 character text; negative uncertainty or invalid options fail.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('format', value, uncertainty, digits, style, exponent, always_sign);
end
