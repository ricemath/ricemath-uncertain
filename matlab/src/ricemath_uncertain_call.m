function result = ricemath_uncertain_call(name, varargin)
    % RICEMATH_UNCERTAIN_CALL Convert real inputs to double and broadcast their shapes.
    % Handles are opaque IDs owned by the gateway; free them after use.
    % Copyright (c) 2026 Kevin J. Rice
    if any(strcmp(name, {'correlated_values', 'covariance_matrix', 'monte_carlo'}))
        if strcmp(name, 'monte_carlo')
            for index = [1, 3]
                value = varargin{index};
                if isnumeric(value) && isreal(value) && ~issparse(value)
                    varargin{index} = double(value);
                end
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
                value = varargin{index};
                if isnumeric(value) && isreal(value) && ~issparse(value)
                    varargin{index} = double(value);
                end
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
