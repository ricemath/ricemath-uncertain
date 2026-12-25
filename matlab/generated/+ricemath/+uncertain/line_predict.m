function varargout = line_predict(params, cov, x)
% LINE_PREDICT Call the C library line_predict operation.
% Usage: [result, err] = ricemath.uncertain.line_predict(params, cov, x).
% With one output a C status throws; with two, err holds the status, no throw.
%   Data vectors are real columns of one length n; rho (and upper) may be []; matrices are MATLAB matrices.
%   scale: 0 or 1. Names follow the C header.
% Output: a struct (fit and mean results: params, cov, chi2, dof, ...), a number, or a column of weights; values are never handles except the field value of weighted_mean_of, which is owned.
% Free owned IDs with ricemath.uncertain.free; clones retain correlations.
% Errors: ricemath:uncertain:<C status name>, or invalid_argument.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_uncertain_call('line_predict', params, cov, x);
end
