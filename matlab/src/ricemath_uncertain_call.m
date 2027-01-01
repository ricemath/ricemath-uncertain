function [result, err] = ricemath_uncertain_call(name, varargin)
    % RICEMATH_UNCERTAIN_CALL Call the gateway; a C status throws or fills err.
    % One output: a C status throws ricemath:uncertain:<kind name>.
    % Two outputs: result is [] and err holds status, kind_name, message and the
    % set detail fields; err is [] on success. Argument errors always throw.
    % Copyright (c) 2026 Kevin J. Rice
    err = [];
    try
        result = call_core(name, varargin{:});
    catch caught
        status = status_of(caught.identifier);
        if status == 0
            rethrow(caught);
        end
        kind = caught.identifier(numel('ricemath:uncertain:') + 1:end);
        message = display_text(kind, caught.message);
        if nargout < 2
            error(caught.identifier, '%s', message);
        end
        result = [];
        err = struct('status', status, 'kind_name', kind, 'message', message);
    end
end

function status = status_of(identifier)
    % Return the C status code of a gateway error identifier, or 0 for none.
    status = 0;
    prefix = 'ricemath:uncertain:';
    if strncmp(identifier, prefix, numel(prefix))
        kind = identifier(numel(prefix) + 1:end);
        for code = 1:32
            if strcmp(strrep(ricemath_uncertain_mex('status_name', code), ' ', '_'), kind)
                status = code;
            end
        end
    end
end

function text = display_text(kind, fallback)
    % Words of the Rust Display text for each core error kind.
    kinds = {'invalid_std_dev', 'dimension_mismatch', 'non_finite_covariance', ...
             'not_symmetric', 'not_positive_semidefinite', 'var_id_exhausted'};
    texts = {'standard deviation must be nonnegative and not NaN', ...
             'covariance dimensions do not match nominal values', ...
             'covariance entries must be finite', ...
             'covariance matrix is not symmetric', ...
             'covariance matrix is not positive semidefinite', ...
             'independent input identities exhausted'};
    text = fallback;
    suffix = [' (' kind ')'];
    position = find(strcmp(kinds, kind), 1);
    if ~isempty(position)
        text = [texts{position} suffix];
    end
end

function result = call_core(name, varargin)
    % Convert real inputs to double and broadcast their shapes.
    % Handles are opaque IDs owned by the gateway; free them after use.
    % Copyright (c) 2026 Kevin J. Rice
    if any(strcmp(name, {'format', 'parse'}))
        result = ricemath_uncertain_mex(name, varargin{:});
        return
    end
    if any(strcmp(name, stats_names()))
        % Data-array functions: no broadcasting; the gateway checks the lengths.
        for index = 1:numel(varargin)
            varargin{index} = real_input(varargin{index});
        end
        result = ricemath_uncertain_mex(name, varargin{:});
        return
    end
    if any(strcmp(name, {'correlated_values', 'covariance_matrix', 'monte_carlo'}))
        if strcmp(name, 'monte_carlo')
            for index = [1, 3]
                varargin{index} = real_input(varargin{index});
            end
            [varargin{2}, check] = ricemath_uncertain_guard(varargin{2});
            try
                result = ricemath_uncertain_mex(name, varargin{:});
            catch caught
                check();
                rethrow(caught);
            end
            check();
        else
            for index = 1:numel(varargin)
                varargin{index} = real_input(varargin{index});
            end
            result = ricemath_uncertain_mex(name, varargin{:});
        end
        return
    end
    shape = 0;
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            error('ricemath:uncertain:invalid_argument', 'Inputs must be full real arrays.');
        end
        varargin{index} = double(value);
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    for index = 1:numel(varargin)
        target = size(shape);
        source = size(varargin{index});
        dimensions = max(numel(target), numel(source));
        target(end + 1:dimensions) = 1;
        source(end + 1:dimensions) = 1;
        varargin{index} = repmat(varargin{index}, target ./ max(source, 1));
    end
    result = ricemath_uncertain_mex(name, varargin{:});
end

function names = stats_names()
    % Names of the fit, line fit and weighted mean functions (struct results).
    names = {'fit_line_weighted', 'fit_line_york', 'fit_polynomial', 'fit_linear_model', ...
             'fit_gls', 'line_predict', 'fit_line_bces', 'line_chi2', 'line_ln_likelihood', ...
             'fit_line_scatter', 'line_scatter_at_chi2', 'fit_line_scatter_ml', ...
             'fit_line_bayes', ...
             'weighted_mean', 'weighted_mean_scaled', 'weighted_mean_correlated', ...
             'weights_of_mean', 'weighted_mean_of'};
end

function value = real_input(value)
    % Convert numeric vectors without changing invalid arguments before MEX validation.
    if isnumeric(value) && isreal(value) && ~issparse(value)
        value = double(value);
    end
end
