function test_replay()
    % TEST_REPLAY Replay every R line of the Rust core record list through the wrappers.
    % Status, result bits (NaN by bits) and the detail field must match the Rust core.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_UNCERTAIN_RESULTS');
    if isempty(path)
        error('replay:unset', 'Set RICEMATH_UNCERTAIN_RESULTS to the core_results output file.');
    end
    lines = read_records(path);
    checked = 0;
    declared = -1;
    seen = {};
    differences = {};
    for index = 1:numel(lines)
        fields = strsplit(lines{index}, "\t", 'CollapseDelimiters', false);
        if strcmp(fields{1}, 'END')
            declared = str2double(fields{2});
        elseif strcmp(fields{1}, 'R')
            checked = checked + 1;
            seen{end + 1} = fields{2}; %#ok<AGROW>
            reason = compare(fields);
            if ~isempty(reason)
                differences{end + 1} = sprintf('line %d (%s): %s', index, fields{2}, reason); %#ok<AGROW>
            end
        end
    end
    printf('replayed %d lines, %d differences\n', checked, numel(differences));
    printf('%s\n', differences{1:min(10, numel(differences))});
    assert(isempty(differences));
    assert(checked == declared, 'count %d differs from END %d', checked, declared);
    bound = setdiff(ricemath_uncertain_mex('functions'), {'free', 'version', 'status_name'});
    missing = setdiff(bound, seen);
    printf('functions without an R line: %s\n', strjoin(missing, ' '));
end

function lines = read_records(path)
    % Read the record list; with the JSON mode file, run the producer in record mode.
    text = fileread(path);
    if isempty(strfind(text, sprintf('\nEND\t'))) %#ok<STREMP>
        root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
        path = [tempname() '.tsv'];
        command = sprintf(['cd "%s" && cargo run --offline --locked --quiet -p ', ...
                           'ricemath-uncertain-wasm --example core_results -- --records > "%s"'], ...
                          root, path);
        assert(system(command) == 0, 'the record producer failed');
        cleanup = onCleanup(@() delete(path));
        text = fileread(path);
    end
    lines = strsplit(strtrim(text), "\n");
end

function values = hex_list(text)
    % Decode a list of IEEE hexadecimal words separated by semicolons.
    values = [];
    if ~strcmp(text, '-')
        parts = strsplit(text, ';');
        values = cellfun(@hex2num, parts);
    end
end

function reason = compare_bits(actual, expected)
    % Compare one double with a bits word; NaN matches by NaN.
    reason = '';
    if strcmp(expected, 'nan')
        ok = isnan(actual);
    else
        ok = strcmp(num2hex(actual), expected);
    end
    if ~ok
        reason = sprintf('result %s, expected %s', num2hex(actual), expected);
    end
end

function reason = compare(fields)
    % Run one R line through the public wrappers and describe the first difference.
    name = fields{2};
    nominals = hex_list(fields{3});
    spread = hex_list(fields{4});
    status = str2double(fields{6});
    caller = @(varargin) feval(['ricemath.uncertain.' name], varargin{:});
    if strcmp(name, 'new')
        [~, err] = ricemath.uncertain.new(nominals, spread);
    elseif strcmp(name, 'correlated_values')
        [~, err] = ricemath.uncertain.correlated_values(nominals, spread);
    else
        handles = ricemath.uncertain.new(nominals(:), sqrt(spread(:) .^ 2));
        params = argument_list(fields{5}, handles);
        if strcmp(name, 'exact')
            params = {nominals(1)};
        end
        [value, err] = caller(params{:});
        reason = compare_result(name, value, fields{7});
        ricemath.uncertain.free(handles);
        if strcmp(name, 'clone') || strcmp(name, 'exact') || isempty(strfind(fields{7}, '/')) == 0
            ricemath.uncertain.free(value);
        end
        if ~isempty(reason)
            return
        end
    end
    reason = compare_error(err, status, fields{8});
end

function params = argument_list(text, handles)
    % Decode argument tokens: i<k> is input k, c<hex> is a plain double.
    params = {};
    for token = strsplit(text, ',')
        word = token{1};
        if word(1) == 'i'
            params{end + 1} = handles(str2double(word(2:end)) + 1); %#ok<AGROW>
        elseif word(1) == 'c'
            params{end + 1} = hex2num(word(2:end)); %#ok<AGROW>
        end
    end
end

function reason = compare_result(name, value, expected)
    % Compare a scalar result, or the nominal/std_dev pair of a handle result.
    scalar = {'nominal', 'std_dev', 'variance', 'covariance', 'correlation'};
    if any(strcmp(name, scalar))
        reason = compare_bits(value, expected);
    else
        words = strsplit(expected, '/');
        reason = compare_bits(ricemath.uncertain.nominal(value), words{1});
        if isempty(reason)
            reason = compare_bits(ricemath.uncertain.std_dev(value), words{2});
        end
    end
end

function reason = compare_error(err, status, detail)
    % Compare the status and the detail field; a dash means no detail.
    reason = '';
    actual = 0;
    if ~isempty(err)
        actual = err.status;
    end
    if actual ~= status
        reason = sprintf('status %d, expected %d', actual, status);
    elseif ~isempty(err) && strcmp(detail, '-') && ~isequal(fieldnames(err)', ...
                                                          {'status', 'kind_name', 'message'})
        reason = 'detail fields set, expected none';
    end
end

%!test
%! test_replay();
%!test
%! saved = getenv('RICEMATH_UNCERTAIN_RESULTS');
%! setenv('RICEMATH_UNCERTAIN_RESULTS', '');
%! message = '';
%! try
%!   test_replay();
%! catch caught
%!   message = caught.message;
%! end
%! setenv('RICEMATH_UNCERTAIN_RESULTS', saved);
%! assert(~isempty(strfind(message, 'RICEMATH_UNCERTAIN_RESULTS')));
