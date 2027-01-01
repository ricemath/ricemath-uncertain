function test_text()
    % TEST_TEXT Replay the shared format and parse examples.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'plain_api.tsv')), "\n");
    count = 0;
    for index = 1:numel(lines)
        line = lines{index};
        row = regexp(line, '^format_uncertain\(([^,]+), ([^,]+),.*Ok\("([^"]+)"', 'tokens', 'once');
        if ~isempty(row)
            value = str2double(strrep(row{1}, '_', ''));
            uncertainty = str2double(strrep(row{2}, '_', ''));
            assert(strcmp(ricemath.uncertain.format(value, uncertainty, 2, 0, 0, 0), row{3}));
            count = count + 1;
        end
        row = regexp(line, '^parse_uncertain\("([^"]+)".*Ok\(\(([^,]+), ([^)]+)', 'tokens', 'once');
        if ~isempty(row)
            got = ricemath.uncertain.parse(row{1}, 0);
            assert(got, [str2double(row{2}), str2double(row{3})]);
            count = count + 1;
        end
    end
    assert(count == 4);
end

%!test
%! test_text();
%!test
%! for bad = {'', '1(2', '1+/- -2', '1junk'}
%!     [value, err] = ricemath.uncertain.parse(bad{1}, 0);
%!     assert(isempty(value) && ~isempty(err));
%! end
%!test
%! assert(ricemath.uncertain.parse('1.5e3', 1), [1500, 100]);
%! fail('ricemath.uncertain.format(1, -1, 2, 0, 0, 0)');
