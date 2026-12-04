function test_errors()
    % TEST_ERRORS Check both output forms for each error kind that the fixtures hold.
    % Copyright (c) 2026 Kevin J. Rice
    cov = {[1, 0, 0, 1], [1], [Inf, 0, 0, 1], [1, 3, -3, 1], [1, 3, 3, 1]};
    kinds = {'dimension_mismatch', 'dimension_mismatch', 'non_finite_covariance', ...
             'not_symmetric', 'not_positive_semidefinite'};
    codes = [2, 2, 3, 4, 8];
    [r, err] = ricemath.uncertain.new(1, -1);
    check_error(r, err, 1, 'invalid_std_dev');
    expected = 'standard deviation must be nonnegative and not NaN (invalid_std_dev)';
    assert(strcmp(err.message, expected));
    assert(isequal(fieldnames(err)', {'status', 'kind_name', 'message'}));
    for index = 2:numel(kinds)
        [r, err] = ricemath.uncertain.correlated_values([1, 2], cov{index});
        check_error(r, err, codes(index), kinds{index});
    end
    [r, err] = ricemath.uncertain.new(1, 0.5);
    assert(isempty(err) && ~isempty(r));
    ricemath.uncertain.free(r);
end

function check_error(r, err, status, kind)
    % The two-output form returns the error; the one-output form throws it.
    assert(isempty(r));
    assert(err.status == status && strcmp(err.kind_name, kind));
    identifier = '';
    try
        ricemath.uncertain.new(1, -1);
    catch caught
        identifier = caught.identifier;
    end
    assert(strcmp(identifier, 'ricemath:uncertain:invalid_std_dev'));
end

%!test
%! test_errors();
