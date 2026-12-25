function test_stats()
    % TEST_STATS Replay the combine, fit and line-fit fixtures and check one invalid input each.
    % Tolerances come from the fixture headers; the fixtures are read in place.
    % Copyright (c) 2026 Kevin J. Rice
    root = fullfile(fileparts(mfilename('fullpath')), '..', '..', 'tests', 'fixtures');
    check_combine(read_json(fullfile(root, 'combine.json')));
    check_fit(read_json(fullfile(root, 'fit.json')));
    check_scatter(read_json(fullfile(root, 'line_scatter.json')));
    check_chain(read_json(fullfile(root, 'line_bayes.json')));
    check_direct();
    check_invalid();
end

function document = read_json(path)
    % Read one fixture file.
    document = jsondecode(fileread(path));
end

function values = nums(value)
    % Numbers of a fixture list; exact values are stored as text.
    if iscell(value)
        values = str2double(value(:));
    else
        values = double(value(:));
    end
end

function matrix = rows(value, count)
    % A row-major flat list as a MATLAB matrix of count columns.
    matrix = reshape(nums(value), count, [])';
end

function check_close(got, want, tol, label)
    % The largest difference, scaled by the largest absolute wanted entry (at least 1 for 0).
    got = got(:);
    want = want(:);
    scale = max(abs(want));
    if scale == 0
        scale = 1;
    end
    assert(max(abs(got - want)) / scale <= tol, '%s: got %s want %s', ...
           label, mat2str(got), mat2str(want));
end

function check_combine(document)
    % weighted_mean, weighted_mean_scaled, weighted_mean_correlated,
    % weights_of_mean, weighted_mean_of.
    tol = document.header.tolerance_rel;
    for index = 1:numel(document.cases)
        c = document.cases(index);
        if iscell(document.cases)
            c = document.cases{index};
        end
        x = nums(c.x);
        if strcmp(c.kind, 'plain')
            r = ricemath.uncertain.weighted_mean(x, nums(c.u));
            s = ricemath.uncertain.weighted_mean_scaled(x, nums(c.u));
            check_close(s.u_external, str2double(c.u_scaled), tol, [c.name ' u_scaled']);
            check_close(ricemath.uncertain.weights_of_mean(nums(c.u)), nums(c.weights), ...
                        tol, 'weights');
        else
            r = ricemath.uncertain.weighted_mean_correlated(x, rows(c.cov, numel(x)));
        end
        check_close([r.mean, r.u_internal, r.chi2, r.dof, r.birge_ratio, r.u_external], ...
                    [str2double(c.mean), str2double(c.u_internal), str2double(c.chi2), c.dof, ...
                     str2double(c.birge_ratio), str2double(c.u_external)], tol, c.name);
    end
end

function check_fit(document)
    % fit_line_weighted, fit_line_york, fit_polynomial, fit_linear_model, fit_gls.
    tol = document.header.tolerance_rel;
    for index = 1:numel(document.cases)
        c = document.cases(index);
        if iscell(document.cases)
            c = document.cases{index};
        end
        x = nums(c.x);
        y = nums(c.y);
        n = numel(x);
        switch c.kind
            case 'weighted_line'
                r = ricemath.uncertain.fit_line_weighted(x, y, nums(c.sy), 0);
            case 'york'
                r = ricemath.uncertain.fit_line_york(x, y, nums(c.sx), nums(c.sy), nums(c.rho), 0);
            case 'polynomial'
                r = ricemath.uncertain.fit_polynomial(x, y, nums(c.sy), c.degree, 0);
            case 'linear_model'
                r = ricemath.uncertain.fit_linear_model(rows(c.design, c.p), y, nums(c.sy), 0);
            otherwise
                r = ricemath.uncertain.fit_gls(rows(c.design, c.p), y, rows(c.covy, n), 0);
        end
        label = c.name;
        check_close(r.params, nums(c.params), tol, [label ' params']);
        check_close(r.cov', reshape(nums(c.cov), numel(r.params), [])', tol, [label ' cov']);
        check_close(r.chi2, str2double(c.chi2), tol, [label ' chi2']);
        assert(r.dof == c.dof, [label ' dof']);
    end
end

function check_scatter(document)
    % fit_line_bces (four lines), line_chi2, line_ln_likelihood, fit_line_scatter_ml.
    tol = document.header.tolerance_rel;
    lines = {'YOnX', 'XOnY', 'Bisector', 'Orthogonal'};
    for index = 1:numel(document.cases)
        c = document.cases(index);
        if iscell(document.cases)
            c = document.cases{index};
        end
        rho = [];
        if ~isempty(c.rho)
            rho = nums(c.rho);
        end
        x = nums(c.x);
        y = nums(c.y);
        sx = nums(c.sx);
        sy = nums(c.sy);
        for line = 1:4
            want = c.bces.(lines{line});
            r = ricemath.uncertain.fit_line_bces(x, y, sx, sy, rho, line - 1);
            check_close(r.params, nums(want.params), tol, lines{line});
            check_close(r.cov(:), reshape(nums(want.cov), 2, 2)', tol, 'bces cov');
            check_close(r.intrinsic_variance, str2double(want.intrinsic_variance), ...
                        tol, 'bces variance');
        end
        e = c.eval;
        chi = ricemath.uncertain.line_chi2(x, y, sx, sy, rho, [e.a; e.b], e.eps);
        check_close(chi, str2double(e.chi2), 1e-12, 'line_chi2');
        ll = ricemath.uncertain.line_ln_likelihood(x, y, sx, sy, rho, [e.a; e.b], e.eps);
        check_close(ll, str2double(e.ln_likelihood), 1e-12, 'line_ln_likelihood');
        m = ricemath.uncertain.fit_line_scatter_ml(x, y, sx, sy, rho);
        check_close(m.params, [str2double(c.ml.a); str2double(c.ml.b)], tol, 'ml params');
        check_close(m.intrinsic_variance, str2double(c.ml.s), tol, 'ml variance');
        check_close(m.ln_likelihood, str2double(c.ml.ln_likelihood), tol, 'ml ln_likelihood');
    end
end

function check_chain(document)
    % fit_line_bayes: the first 50 sweeps equal the independent generator.
    c = document.chain;
    options = [c.components, 0, 50, 1, c.seed];
    r = ricemath.uncertain.fit_line_bayes(nums(c.x), nums(c.y), nums(c.sx), ...
                                          nums(c.sy), nums(c.rho), ...
                                          double(c.upper(:)), options);
    want = c.chain;
    for sweep = 1:50
        for item = 1:3
            w = want(sweep, item);
            assert(abs(r.chain(item, sweep) - w) <= ...
                   document.tolerance_chain_rel * max(abs(w), 1), ...
                   'sweep %d item %d', sweep, item);
        end
    end
end

function check_direct()
    % Functions with no fixture: line_predict, fit_line_scatter,
    % line_scatter_at_chi2, weighted_mean_of.
    p = ricemath.uncertain.line_predict([1; 2], zeros(2), 3);
    assert(p.value == 7 && p.std_dev == 0);
    x = (0:5)';
    y = [0.3; 1.4; 1.6; 3.5; 3.4; 5.4];
    f = ricemath.uncertain.fit_line_scatter(x, y, zeros(6, 1), 0.1 * ones(6, 1), []);
    g = ricemath.uncertain.line_scatter_at_chi2(x, y, zeros(6, 1), 0.1 * ones(6, 1), [], 4);
    assert(f.intrinsic_sd > 0 && f.dof == 4 && abs(f.intrinsic_sd - g.intrinsic_sd) <= 1e-12);
    a = ricemath.uncertain.new(1, 0.1);
    b = ricemath.uncertain.new(3, 0.1);
    m = ricemath.uncertain.weighted_mean_of([a, b]);
    assert(abs(ricemath.uncertain.nominal(m.value) - 2) <= 1e-12 && m.dof == 1);
    ricemath.uncertain.free([a, b, m.value]);
end

function check_invalid()
    % One invalid input for each group; the error kind is the C status name.
    expect_error(@() ricemath.uncertain.weighted_mean([], []), 'combine_empty');
    expect_error(@() ricemath.uncertain.weighted_mean_scaled([1; 2], [1; -1]), ...
                 'combine_invalid_uncertainty');
    expect_error(@() ricemath.uncertain.weights_of_mean([1; -1]), 'combine_invalid_uncertainty');
    expect_error(@() ricemath.uncertain.weighted_mean_correlated([1; 2], [1 0; 0 -1]), ...
                 'combine_not_positive_definite');
    expect_error(@() ricemath.uncertain.weighted_mean_of([]), 'combine_empty');
    x = [0; 1; 2];
    y = [0.1; 1.1; 1.9];
    u = [0.1; 0.1; 0.1];
    x8 = (0:7)';
    expect_error(@() ricemath.uncertain.fit_line_weighted(x, y, [0.1; 0.1; 0], 0), ...
                 'fit_invalid_uncertainty');
    expect_error(@() ricemath.uncertain.fit_line_weighted(x, y, [0.1; 0.1], 0), ...
                 'dimension_mismatch');
    expect_error(@() ricemath.uncertain.fit_line_york(x, y, u, [0.1; 0.1; -1], [], 0), ...
                 'fit_invalid_uncertainty');
    expect_error(@() ricemath.uncertain.fit_polynomial(x, y, [0.1; 0.1; 0.1], 3, 0), ...
                 'fit_too_few_points');
    expect_error(@() ricemath.uncertain.fit_linear_model(ones(3, 2), y, [0.1; 0.1; 0.1], 0), ...
                 'fit_singular');
    expect_error(@() ricemath.uncertain.fit_gls(ones(3, 2), y, eye(3), 0), 'fit_singular');
    expect_error(@() ricemath.uncertain.fit_line_bces(x, y, u, u, [], 9), ...
                 'dimension_mismatch');
    expect_error(@() ricemath.uncertain.line_chi2(x, y, u, u, [], [0; 1], -1), ...
                 'fit_invalid_uncertainty');
    expect_error(@() ricemath.uncertain.line_ln_likelihood(x, y, u, u, [], [0; 1], -1), ...
                 'fit_invalid_uncertainty');
    expect_error(@() ricemath.uncertain.fit_line_scatter(x(1:2), y(1:2), u(1:2), u(1:2), []), ...
                 'fit_too_few_points');
    s6 = 0.1 * ones(6, 1);
    x6 = x8(1:6);
    expect_error(@() ricemath.uncertain.line_scatter_at_chi2(x6, x6, 0 * s6, s6, [], 0), ...
                 'fit_invalid_uncertainty');
    y8 = [0; 1.2; 1.9; 3.3; 3.9; 5.2; 5.9; 7.1];
    s8 = 0.1 * ones(8, 1);
    expect_error(@() ricemath.uncertain.fit_line_scatter_ml(x8, y8, s8, -s8, []), ...
                 'fit_invalid_uncertainty');
    expect_error(@() ricemath.uncertain.fit_line_bayes(x8, y8, s8, -s8, [], [], [3 0 10 1 1]), ...
                 'fit_invalid_uncertainty');
    expect_error(@() ricemath.uncertain.line_predict([1; 2], zeros(2), [1 2]), ...
                 'dimension_mismatch');
end

function expect_error(call, kind)
    % The call must throw ricemath:uncertain:<kind>.
    identifier = '';
    try
        call();
    catch caught
        identifier = caught.identifier;
    end
    assert(strcmp(identifier, ['ricemath:uncertain:' kind]), 'wanted %s, got %s', kind, identifier);
end

%!test
%! test_stats();
