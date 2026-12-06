function test_docs(document)
    % TEST_DOCS Keep docs/matlab.md equal to the example script, its output and the API.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    document = strsplit(document, "\n");
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    shown = fenced_block(document, 'matlab', '## Example');
    assert(strcmp(strjoin(shown, "\n"), strtrim(script)), ...
           'the matlab block of docs/matlab.md differs from matlab/examples/example.m');
    marker = find(strcmp(document, '<!-- expected output of matlab/examples/example.m -->'));
    assert(isscalar(marker), 'the output marker must appear once');
    expected = fenced_block(document(marker:end), 'text', '');
    actual = strsplit(strtrim(evalc(script)), "\n");
    for index = 1:max(numel(expected), numel(actual))
        want = line_at(expected, index);
        got = line_at(actual, index);
        assert(strcmp(want, got), 'docs/matlab.md output line %d: expected "%s", got "%s"', ...
               index, want, got);
    end
    names = ricemath_uncertain_mex('functions');
    whole = strjoin(document, "\n");
    for index = 1:numel(names)
        needle = ['`ricemath.uncertain.' names{index} '('];
        assert(~isempty(strfind(whole, needle)), 'docs/matlab.md does not name %s', names{index});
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
%! fail('test_docs(changed)', 'docs/matlab.md output line 1:');
