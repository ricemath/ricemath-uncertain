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
            args = item.expression.args;
            if ~iscell(args)
                args = num2cell(args);
            end
            inputs = cellfun(@(arg) handles(arg.input + 1), args, 'UniformOutput', false);
            result = feval(['ricemath.uncertain.' item.expression.op], inputs{:});
            for field = {'nominal', 'std_dev'}
                value = feval(['ricemath.uncertain.' field{1}], result);
                assert(strcmpi(dec2hex(typecast(value, 'uint64'), 16), row.(field{1})));
            end
            ricemath.uncertain.free(handles);
            checked = checked + 1;
        end
        line = fgetl(stream);
    end
    assert(checked == 3);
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
%!test
%! x = ricemath.uncertain.exact(zeros(0, 2));
%! assert(size(x), [0, 2]);
%! x = ricemath.uncertain.exact(2);
%! ricemath.uncertain.free(x);
%! fail('ricemath.uncertain.nominal(x)', 'Unknown or freed handle');
%! fail('ricemath.uncertain.exact(1i)', 'full real arrays');
%! fail('ricemath_uncertain_mex(''exact'')', 'argument count');
%! fail('ricemath.uncertain.powi(ricemath.uncertain.exact(2), 0.5)', 'int32');

%!test
%! % Given invalid handle IDs, gateway validation rejects them before C dereferences.
%! for id = [NaN, Inf, -1, 0, 0.5]
%!     try
%!         ricemath.uncertain.nominal(id);
%!         error('expected failure');
%!     catch caught
%!         assert(strcmp(caught.identifier, 'ricemath:uncertain:invalid_argument'));
%!     end
%! end
%!test
%! % Given incompatible arrays, broadcasting fails before creating handles.
%! fail('ricemath.uncertain.new(ones(2, 3), ones(2, 2))');

%!test
%! % Given signed zeros, conversion and broadcasting preserve their Rust input bits.
%! values = [-0.0; 0.0];
%! x = ricemath.uncertain.exact(values);
%! assert(typecast(ricemath.uncertain.nominal(x), 'uint64'), typecast(values, 'uint64'));
%! ricemath.uncertain.free(x);
%! x = ricemath.uncertain.new(values, [0, 1]);
%! expected = repmat(values, 1, 2);
%! actual = ricemath.uncertain.nominal(x);
%! assert(typecast(actual(:), 'uint64'), ...
%!        typecast(expected(:), 'uint64'));
%! ricemath.uncertain.free(x);

%!test
%! % Given released IDs, when allocating again, then stale IDs cannot alias live handles.
%! old = ricemath.uncertain.exact([1, 2]);
%! ricemath.uncertain.free(old);
%! live = ricemath.uncertain.exact([3, 4]);
%! assert(~any(ismember(live, old)));
%! fail('ricemath.uncertain.clone(old)', 'Unknown or freed handle');
%! assert(ricemath.uncertain.nominal(live), [3, 4]);
%! ricemath.uncertain.free(live);

%!test
%! % Given a partial array error, when calling again, then earlier live values still work.
%! x = ricemath.uncertain.new([1, 2], 0.5);
%! fail('ricemath.uncertain.new([3, 4], [0.5, -1])', 'invalid_std_dev');
%! fail('ricemath.uncertain.powi(x, [1, 0.5])', 'int32');
%! fail('ricemath.uncertain.clone([x(1), 0])', 'Unknown or freed handle');
%! assert(ricemath.uncertain.nominal(x), [1, 2]);
%! assert(ricemath.uncertain.std_dev(x), [0.5, 0.5]);
%! ricemath.uncertain.free(x);
