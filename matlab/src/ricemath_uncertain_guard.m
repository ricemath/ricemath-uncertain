function [guarded, check] = ricemath_uncertain_guard(callback)
    % RICEMATH_UNCERTAIN_GUARD Keep callback errors until the library returns.
    % Copyright (c) 2026 Kevin J. Rice
    if ~isa(callback, 'function_handle')
        error('ricemath:uncertain:invalid_argument', 'Expected a function handle.');
    end
    saved = [];
    guarded = @Invoke;
    check = @Raise_Saved;

    function result = Invoke(values)
        result = NaN;
        if ~isempty(saved)
            return
        end
        try
            result = callback(values);
            if ~isnumeric(result) || ~isreal(result) || ~isscalar(result) || issparse(result)
                error('ricemath:uncertain:callback_error', 'Callback must return a real scalar.');
            end
            result = double(result);
        catch caught
            saved = caught;
            result = NaN;
        end
    end

    function Raise_Saved()
        if ~isempty(saved)
            rethrow(saved);
        end
    end

end
