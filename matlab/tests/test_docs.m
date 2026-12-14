function test_docs(document)
    % TEST_DOCS Run each example of docs/matlab.md and compare its output with the page.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    document = strsplit(document, "\n");
    stop = find(strcmp(document, '## Technical notes'), 1);
    if ~isempty(stop)
        document = document(1:stop - 1);
    end
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    first = find(strcmp(document, '## Quick start'), 1);
    shown = fenced_block(document(first:end), 'matlab');
    assert(strcmp(strjoin(shown, "\n"), strtrim(script)), ...
           'the first Quick start block of docs/matlab.md differs from matlab/examples/example.m');
    count = 0;
    index = 1;
    while index <= numel(document)
        if strcmp(document{index}, '```matlab')
            code = strjoin(fenced_block(document(index:end), 'matlab'), "\n");
            after = index + numel(strsplit(code, "\n")) + 2;
            next = after + find(~cellfun(@isempty, document(after:end)), 1) - 1;
            if strcmp(document{next}, 'Its output:')
                next = next + 1 + find(~cellfun(@isempty, document(next + 1:end)), 1) - 1;
            end
            if strcmp(document{next}, '```text')
                check_example(code, fenced_block(document(next:end), 'text'));
                count = count + 1;
            end
            index = next;
        end
        index = index + 1;
    end
    names = ricemath_uncertain_mex('functions');
    assert(count >= numel(names), 'docs/matlab.md has too few checked examples: %d', count);
    whole = strjoin(document, "\n");
    for k = 1:numel(names)
        needle = ['ricemath.uncertain.' names{k} '('];
        assert(~isempty(strfind(whole, needle)), 'docs/matlab.md does not name %s', names{k});
        assert(~isempty(strfind(whole, ['### `' names{k} '`'])), ...
               'docs/matlab.md has no section for %s', names{k});
    end
end

function check_example(code, expected)
    % Run code, and compare its printed output with the lines in expected.
    actual = strsplit(strtrim(evalc(code)), "\n");
    for k = 1:max(numel(expected), numel(actual))
        want = line_at(expected, k);
        got = line_at(actual, k);
        assert(strcmp(want, got), 'docs/matlab.md output line %d: expected "%s", got "%s"', ...
               k, want, got);
    end
end

function text = line_at(lines, index)
    % Return line index of a cell array, or a marker text past the end.
    text = '<missing>';
    if index <= numel(lines)
        text = lines{index};
    end
end

function block = fenced_block(lines, language)
    % Lines of the first fenced block of a language at the start of lines.
    first = find(strcmp(lines, ['```' language]), 1) + 1;
    last = find(strcmp(lines(first:end), '```'), 1) + first - 2;
    block = lines(first:last);
end

%!test
%! test_docs();

%!test
%! % Given changed output, when checked, then the failure names its output line.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! changed = strrep(document, 'add: 14 +- 0.5', 'add: changed');
%! assert(~strcmp(changed, document));
%! fail('test_docs(changed)', 'docs/matlab.md output line 1:');
