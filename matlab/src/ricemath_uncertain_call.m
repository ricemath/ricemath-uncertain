function result = ricemath_uncertain_call(name, varargin)
    % RICEMATH_UNCERTAIN_CALL Convert real inputs to double and broadcast their shapes.
    % Handles are opaque IDs owned by the gateway; free them after use.
    % Copyright (c) 2026 Kevin J. Rice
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
        varargin{index} = bsxfun(@plus, varargin{index}, zeros(size(shape)));
    end
    result = ricemath_uncertain_mex(name, varargin{:});
end
