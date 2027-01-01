function varargout = parse(text, implied_last_digit)
% PARSE Call the C library parse operation.
% Usage: [result, err] = ricemath.uncertain.parse(text, implied_last_digit).
% With one output a C status throws; with two, err holds the status, no throw.
%   text: one character row; implied_last_digit: 0 or 1.
% Output: row [value, uncertainty], in the units of the text; bad text fails.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('parse', text, implied_last_digit);
end
