function test_docs(document)
    % TEST_DOCS Keep docs/matlab.md equal to the example script, its outputs and the API.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    document = strsplit(document, "\n");
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    shown = fenced_block(document, 'matlab', '### The example script');
    assert(strcmp(strjoin(shown, "\n"), strtrim(script)), ...
           'the matlab block of docs/matlab.md differs from matlab/examples/example.m');
    marker = find(strcmp(document, '<!-- expected output of matlab/examples/example.m -->'));
    assert(isscalar(marker), 'the output marker must appear once');
    expected = fenced_block(document(marker:end), 'text', '');
    compare_output(expected, strsplit(strtrim(evalc(script)), "\n"), 'example script');
    check_pairs(document);
    names = ricemath_uncertain_mex('functions');
    whole = strjoin(document, "\n");
    for index = 1:numel(names)
        needle = ['`ricemath.uncertain.' names{index} '('];
        assert(~isempty(strfind(whole, needle)), 'docs/matlab.md does not name %s', names{index});
        header = ['### `' names{index} '`'];
        assert(any(strcmp(document, header)), 'docs/matlab.md has no section %s', header);
    end
end

function check_pairs(document)
    % Run each matlab block that a blank line and a text block follow; compare the output.
    count = 0;
    index = 1;
    while index <= numel(document) - 3
        if strcmp(document{index}, '```matlab')
            last = find(strcmp(document(index + 1:end), '```'), 1) + index;
            if last + 2 <= numel(document) && isempty(document{last + 1}) ...
                    && strcmp(document{last + 2}, '```text')
                finish = find(strcmp(document(last + 3:end), '```'), 1) + last + 2;
                code = strjoin(document(index + 1:last - 1), "\n");
                label = sprintf('example near line %d', index);
                compare_output(document(last + 3:finish - 1), ...
                               strsplit(strtrim(evalc(code)), "\n"), label);
                count = count + 1;
            end
            index = last;
        end
        index = index + 1;
    end
    assert(count >= 50, 'docs/matlab.md has only %d runnable examples', count);
end

function compare_output(expected, actual, label)
    % Compare two cell arrays of lines. A failure names the line.
    for index = 1:max(numel(expected), numel(actual))
        want = line_at(expected, index);
        got = line_at(actual, index);
        assert(strcmp(want, got), 'docs/matlab.md %s, output line %d: expected "%s", got "%s"', ...
               label, index, want, got);
    end
end

function text = line_at(lines, index)
    % Return line index of a cell array, or a marker text past the end.
    text = '<missing>';
    if index <= numel(lines)
        text = lines{index};
    end
end

function block = fenced_block(lines, language, after)
    % Lines of the first fenced block of a language that follows the heading text after.
    start = 1;
    if ~isempty(after)
        start = find(strcmp(lines, after), 1);
    end
    first = find(strcmp(lines(start:end), ['```' language]), 1) + start;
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
%! fail('test_docs(changed)', 'docs/matlab.md example script, output line 1:');

%!test
%! % Given a changed example result, when checked, then the failure names the example.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! changed = strrep(document, '10 +- 0.3', '11 +- 0.3');
%! assert(~strcmp(changed, document));
%! fail('test_docs(changed)', 'docs/matlab.md example near line');
