function test_coverage()
    % TEST_COVERAGE Each function of the C header has a MATLAB function, or a reason below.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    header = fileread(fullfile(root, 'capi', 'include', 'ricemath_uncertain.h'));
    folder = fullfile(root, 'matlab', 'generated', '+ricemath', '+uncertain');
    names = cellfun(@(f) f(1:end - 2), {dir(fullfile(folder, '*.m')).name}, 'UniformOutput', false);
    allowed = exceptions();
    assert(isempty(missing(header, names, allowed)), 'the header has functions that matlab/ lacks');
    gone = missing(header, setdiff(names, {'weights_of_mean', 'fit_gls'}), allowed);
    assert(isequal(sort(gone), {'fit_gls', 'weights_of_mean'}), ...
           'a folder without weights_of_mean and fit_gls must name both, got %s', ...
           strjoin(gone, ' '));
    reasons = struct2cell(allowed);
    for k = 1:numel(reasons)
        assert(numel(reasons{k}) > 10, 'an exception needs a reason');
    end
    for key = fieldnames(allowed)'
        assert(~isempty(strfind(header, ['rm_uncertain_' key{1} '('])), ...
               '%s is not in the header', key{1});
    end
end

function list = missing(header, names, allowed)
    % Names of the header functions that are in neither names nor allowed.
    found = regexp(header, 'rm_uncertain_([a-z0-9_]+)\(', 'tokens');
    found = unique(cellfun(@(t) t{1}, found, 'UniformOutput', false));
    assert(numel(found) > 50, 'no function names found in the C header');
    list = {};
    for k = 1:numel(found)
        if ~ismember(found{k}, names) && ~isfield(allowed, found{k})
            list{end + 1} = found{k}; %#ok<AGROW>
        end
    end
end

function allowed = exceptions()
    % C name without the prefix -> reason that MATLAB has no function of that name.
    allowed = struct();
    work = 'the fit functions own their work memory';
    allowed.fit_parameters = ['correlated_values makes correlated handles ', ...
                              'from the params and cov of a fit result'];
    allowed.fit_work_len_normal = work;
    allowed.fit_work_len_gls = work;
    allowed.combine_work_len = 'weighted_mean_correlated owns its work memory';
    allowed.line_bayes_work_len = 'fit_line_bayes owns its work memory';
    allowed.format_f32 = 'single precision is not in this binding';
    allowed.exact_i64 = ['the caller has the plain constructor; this language gets ', ...
                         'the checked one with its next change of the C interface'];
    later = 'OPEN: the ratio interval is not yet in MATLAB; a later task adds it';
    allowed.ratio_interval = later;
    allowed.ratio_interval_of = later;
end

%!test
%! test_coverage();
