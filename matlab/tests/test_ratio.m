function test_ratio()
    % TEST_RATIO Replay every ratio interval case of tests/fixtures/ratio.json, check the absent
    % limit form (NaN) and the correlation that a shared input causes.
    % Tolerance comes from the fixture header; the fixture is read in place.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    path = fullfile(here, '..', '..', 'tests', 'fixtures', 'ratio.json');
    document = jsondecode(fileread(path));
    tol = document.header.tolerance_rel_f64;
    cases = document.cases;
    for index = 1:numel(cases)
        check_case(cases{index}, tol);
    end
    assert(numel(cases) > 400);
    check_absent();
    check_shared();
end

function check_case(c, tol)
    % One oracle row: the kind is equal and each limit agrees, or is NaN where absent.
    r = ricemath.uncertain.ratio_interval(str2double(c.a), str2double(c.u_a), ...
        str2double(c.b), str2double(c.u_b), str2double(c.correlation), ...
        str2double(c.k));
    switch c.kind
        case 'Bounded'
            want = [str2double(c.lower), str2double(c.upper)];
        case 'Outside'
            want = [str2double(c.at_most), str2double(c.at_least)];
        case 'AtMost'
            want = [NaN, str2double(c.x)];
        case 'AtLeast'
            want = [str2double(c.x), NaN];
        otherwise
            want = [NaN, NaN];
    end
    assert(strcmp(r.kind, c.kind), '%s: kind %s', c.name, r.kind);
    scale = max([0, abs(want(~isnan(want)))]);
    got = [r.low, r.high];
    assert(isequal(isnan(got), isnan(want)), '%s: absent limit differs', c.name);
    present = ~isnan(want);
    assert(all(abs(got(present) - want(present)) <= tol * scale), '%s: limits differ', c.name);
end

function check_absent()
    % Outside and Unlimited name their kind; a limit that does not exist is NaN, not a number.
    outside = ricemath.uncertain.ratio_interval(10, 0.5, 4, 2.4, 0, 1.96);
    assert(strcmp(outside.kind, 'Outside') && outside.low < 0 && outside.high > 0);
    all_values = ricemath.uncertain.ratio_interval(0, 1, 0, 1, 0, 1.96);
    assert(strcmp(all_values.kind, 'Unlimited') && isnan(all_values.low) && isnan(all_values.high));
    [~, status] = ricemath.uncertain.ratio_interval(10, 0.5, 0, 0, 0, 2);
    assert(~isempty(status));
end

function check_shared()
    % a = x + y and b = x share x, so the correlation is u_x / u_a.
    x = ricemath.uncertain.new(10, 0.5);
    y = ricemath.uncertain.new(1, 0.3);
    a = ricemath.uncertain.add(x, y);
    shared = ricemath.uncertain.ratio_interval_of(a, x, 2);
    ua = ricemath.uncertain.std_dev(a);
    by_number = ricemath.uncertain.ratio_interval( ...
        ricemath.uncertain.nominal(a), ua, 10, 0.5, 0.5 / ua, 2);
    assert(strcmp(shared.kind, by_number.kind));
    assert(abs(shared.low - by_number.low) <= 1e-9 * abs(by_number.high));
    assert(abs(shared.high - by_number.high) <= 1e-9 * abs(by_number.high));
    ricemath.uncertain.free([x, y, a]);
end

%!test
%! test_ratio();
