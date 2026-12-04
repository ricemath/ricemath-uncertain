function test_shapes()
    % TEST_SHAPES Compare slice and callback results with one Rust core_results run.
    % Expected bits are read from that run, not handwritten fixture values.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    data = jsondecode(fileread(fullfile(root, 'tools', 'oracle', 'cases_arith.json')));
    item = data.cases(1);
    if iscell(item)
        item = item{1};
    end
    stream = fopen(getenv('RICEMATH_UNCERTAIN_RESULTS'), 'r');
    cleanup = onCleanup(@() fclose(stream));
    checked = 0;
    line = fgetl(stream);
    while ischar(line)
        row = jsondecode(line);
        if isfield(row, 'file') && strcmp(row.file, 'cases_arith.json') && row.id == item.id
            x = ricemath.uncertain.correlated_values(item.nominals(:)', ...
                                                     reshape(item.covariance', [], 1));
            assert(size(x), [numel(item.nominals), 1]);
            assert(ricemath.uncertain.nominal(x), item.nominals(:));
            matrix = reshape(row.matrix, numel(x) + 1, [])';
            expected = reshape(matrix(2:end, 2:end)', [], 1);
            actual = ricemath.uncertain.covariance_matrix(x');
            assert(size(actual), [numel(x)^2, 1]);
            assert(isequal(lower(cellstr(dec2hex(typecast(actual, 'uint64'), 16))), expected));
            ricemath.uncertain.free(x);
            checked = checked + 1;
        elseif isfield(row, 'mc') && strcmp(row.mc, 'linear')
            x = [ricemath.uncertain.new(2, 0.3); ...
                 ricemath.uncertain.correlated_values([1, -0.5], [0.04, 0.012, 0.012, 0.09])];
            callback = @(v) 3 * v(1) - 2 * v(2) + 0.5 * v(3) + 1;
            actual = ricemath.uncertain.monte_carlo(x, callback, row.samples, str2double(row.seed));
            expected = {row.mean; row.std_dev; row.low; row.high};
            assert(size(actual), [5, 1]);
            assert(actual(5) == row.samples);
            assert(isequal(lower(cellstr(dec2hex(typecast(actual(1:4), 'uint64'), 16))), expected));
            ricemath.uncertain.free(x);
            checked = checked + 1;
        end
        line = fgetl(stream);
    end
    assert(checked == 2);
end

%!test
%! % Given valid vectors, when wrappers run, then results match the Rust run bits.
%! test_shapes();
%!test
%! % Given an invalid covariance length, when called, then its identifier survives.
%! try
%!     ricemath.uncertain.correlated_values([1, 2], [1, 0, 1]);
%!     error('expected failure');
%! catch caught
%!     assert(strcmp(caught.identifier, 'ricemath:uncertain:dimension_mismatch'));
%! end
%!test
%! % Given a failing callback, when C returns, then the original error is rethrown.
%! try
%!     ricemath.uncertain.monte_carlo([], @(v) error('user:failure', 'original'), 2, 0);
%!     error('expected failure');
%! catch caught
%!     assert(strcmp(caught.identifier, 'user:failure'));
%!     assert(strcmp(caught.message, 'original'));
%! end
%!test
%! % Given empty slices, when called, then empty buffers and constant samples work.
%! assert(size(ricemath.uncertain.correlated_values([], [])), [0, 1]);
%! assert(size(ricemath.uncertain.covariance_matrix([])), [0, 1]);
%! assert(ricemath.uncertain.monte_carlo([], @(v) 7 + numel(v), 2, uint64(0)), [7; 0; 7; 7; 2]);
%! for callback = {@(v) [1, 2], @(v) 1i, @(v) 'a'}
%!     try
%!         ricemath.uncertain.monte_carlo([], callback{1}, 1, 0);
%!         error('expected failure');
%!     catch caught
%!         assert(strcmp(caught.identifier, 'ricemath:uncertain:callback_error'));
%!     end
%! end
%!test
%! % Given malformed slice/count arguments, when called, then validation rejects them.
%! fail('ricemath.uncertain.covariance_matrix(ones(2))', 'vector');
%! fail('ricemath.uncertain.monte_carlo([], @(v) 0, -1, 0)', 'integer');
%! r = ricemath.uncertain.monte_carlo([], @(v) error('unexpected'), 0, intmax('uint64'));
%! assert(all(isnan(r(1:4))) && r(5) == 0);

%!test
%! % Given a guarded callback error, when invoked again, then the first error stays deferred.
%! [guarded, check] = ricemath_uncertain_guard(@(v) error('user:deferred', 'saved message'));
%! assert(isnan(guarded([])));
%! assert(isnan(guarded([])));
%! try
%!     check();
%!     error('expected failure');
%! catch caught
%!     assert(strcmp(caught.identifier, 'user:deferred'));
%!     assert(strcmp(caught.message, 'saved message'));
%! end
%!test
%! % Given malformed callback results, when C returns, then each becomes a callback error.
%! for callback = {@(v) [], @(v) sparse(1), @(v) {1}, @(v) ones(2)}
%!     try
%!         ricemath.uncertain.monte_carlo([], callback{1}, 2, 0);
%!         error('expected failure');
%!     catch caught
%!         assert(strcmp(caught.identifier, 'ricemath:uncertain:callback_error'));
%!     end
%! end
%!test
%! % Given a callback using another wrapper, when sampled, then nested MEX calls succeed.
%! x = ricemath.uncertain.exact(7);
%! cleanup = onCleanup(@() ricemath.uncertain.free(x));
%! actual = ricemath.uncertain.monte_carlo(x, @(v) ricemath.uncertain.nominal(x), 2, 0);
%! assert(actual, [7; 0; 7; 7; 2]);
%!test
%! % Given vector inputs, when sampled, then the callback receives a column vector.
%! x = ricemath.uncertain.exact([1, 2]);
%! cleanup = onCleanup(@() ricemath.uncertain.free(x));
%! callback = @(v) size(v, 1) + 10 * size(v, 2);
%! assert(ricemath.uncertain.monte_carlo(x, callback, 2, 0), [12; 0; 12; 12; 2]);
