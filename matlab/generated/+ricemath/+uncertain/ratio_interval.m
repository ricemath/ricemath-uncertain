function varargout = ratio_interval(a, u_a, b, u_b, correlation, k)
% RATIO_INTERVAL Call the C library ratio_interval operation.
% Usage: [result, err] = ricemath.uncertain.ratio_interval(a, u_a, b, u_b, correlation, k).
% With one output a C status throws; with two, err holds the status, no throw.
%   Real scalars; ratio_interval_of takes two handle IDs, whose shared inputs set the correlation. k is the coverage factor.
% Output: a struct with kind (text: Bounded, Outside, AtMost, AtLeast or Unlimited), low and high; a limit that does not exist is NaN.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('ratio_interval', a, u_a, b, u_b, correlation, k);
end
