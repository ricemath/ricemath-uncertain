function test_part1()
    % TEST_PART1 Check the gateway against one Rust core_results run and API contracts.
    % Expected hexadecimal bits come from core_results, never handwritten fixtures.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    selected = containers.Map();
    operations = {'add', 'sin', 'erf'};
    for file = {'cases_arith.json', 'cases_math.json'}
        data = jsondecode(fileread(fullfile(root, 'tools', 'oracle', file{1})));
        if ~iscell(data.cases)
            data.cases = num2cell(data.cases);
        end
        for index = 1:numel(data.cases)
            item = data.cases{index};
            if ~isfield(item.expression, 'op') || ...
                    ~any(strcmp(item.expression.op, operations)) || ...
                    ~isequal(item.covariance, diag(diag(item.covariance)))
                continue
            end
            selected([file{1} ':' num2str(item.id)]) = item;
            operations(strcmp(item.expression.op, operations)) = [];
        end
    end
    assert(isempty(operations));
    stream = fopen(getenv('RICEMATH_UNCERTAIN_RESULTS'), 'r');
    assert(stream >= 0);
    cleanup = onCleanup(@() fclose(stream));
    line = fgetl(stream);
    checked = 0;
    while ischar(line) && checked < 3
        row = jsondecode(line);
        if isfield(row, 'id') && isKey(selected, [row.file ':' num2str(row.id)])
            item = selected([row.file ':' num2str(row.id)]);
            handles = ricemath.uncertain.new(item.nominals, sqrt(diag(item.covariance)));
            result = evaluate(item.expression, handles);
            assert_bits(ricemath.uncertain.nominal(result), row.nominal);
            assert_bits(ricemath.uncertain.std_dev(result), row.std_dev);
            ricemath.uncertain.free(handles);
            checked = checked + 1;
        end
        line = fgetl(stream);
    end
    assert(checked == 3);
end

function result = evaluate(node, inputs)
    % EVALUATE Interpret an oracle expression using generated wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    if isfield(node, 'input')
        result = ricemath.uncertain.clone(inputs(node.input + 1));
    elseif isfield(node, 'constant')
        result = ricemath.uncertain.exact(node.constant);
    else
        args = node.args;
        if ~iscell(args)
            args = num2cell(args);
        end
        values = cellfun(@(arg) evaluate(arg, inputs), args, 'UniformOutput', false);
        if any(strcmp(node.op, {'powi', 'powf', 'log'}))
            values{2} = ricemath.uncertain.nominal(values{2});
        end
        result = feval(['ricemath.uncertain.' node.op], values{:});
    end
end

function assert_bits(value, expected)
    % ASSERT_BITS Compare IEEE bits with the Rust run, including domain NaNs.
    % Copyright (c) 2026 Kevin J. Rice
    if strcmp(expected, 'nan')
        assert(isnan(value));
    else
        assert(strcmpi(dec2hex(typecast(value, 'uint64'), 16), expected));
    end
end

%!test
%! test_part1();
%!test
%! x = ricemath.uncertain.new(single([1; 2]), 0.5);
%! y = ricemath.uncertain.add(x, ricemath.uncertain.exact([3, 4, 5]));
%! assert(ricemath.uncertain.nominal(y), [4, 5, 6; 5, 6, 7]);
%! assert(ricemath.uncertain.std_dev(ricemath.uncertain.sub(x, x)), [0; 0]);
%! ricemath.uncertain.free(x);
%!test
%! try
%!     ricemath.uncertain.new(1, -1);
%!     error('expected failure');
%! catch caught
%!     assert(strcmp(caught.identifier, 'ricemath:uncertain:invalid_std_dev'));
%! end
%!test
%! root = fileparts(fileparts(fileparts(which('test_part1'))));
%! text = fileread(fullfile(root, 'Cargo.toml'));
%! version = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(strcmp(ricemath.uncertain.version(), version{1}));
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status == 0);
%! names = strsplit(strtrim(names));
%! assert(isequal(sort(names(:)), sort(ricemath_uncertain_mex('functions')(:))));
%! for index = 1:numel(names)
%!     assert(~isempty(which(['ricemath.uncertain.' names{index}])));
%! end
