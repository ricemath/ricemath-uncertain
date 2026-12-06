function test_pkg(work, mex_file)
    % TEST_PKG Install in a child process so user package settings stay untouched.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 2
        install_package(work, mex_file);
        return
    end
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    mex_file = which('ricemath_uncertain_mex');
    assert(~isempty(mex_file), 'the MEX file must be on the path');
    before = tree_listing(root);
    work = tempname();
    folder_guard = onCleanup(@() remove_folder(work));
    code = sprintf(['warning(''off'', ''Octave:shadowed-function''); ', ...
                    'addpath(''%s''); test_pkg(''%s'', ''%s'');'], ...
                   octave_quote(fullfile(root, 'matlab', 'tests')), ...
                   octave_quote(work), octave_quote(mex_file));
    command = ['octave --no-gui --no-window-system --norc --quiet --eval ' shell_quote(code)];
    [status, output] = system(command);
    assert(status == 0, 'package installation test failed: %s', output);
    clear folder_guard;
    assert(isequal(before, tree_listing(root)), 'the source tree changed');
end

function install_package(work, mex_file)
    % Given a tarball, when installed and loaded, then only installed functions are used.
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    addpath(fullfile(root, 'matlab', 'pkg'));
    tarball = build_pkg(work, mex_file);
    assert(exist(tarball, 'file') == 2);
    % Discard the gateway loaded to build INDEX before loading the installed copy.
    clear ricemath_uncertain_mex;
    pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'octave_packages'));
    pkg('install', '-local', tarball);
    pkg('load', 'ricemath-uncertain');
    installed = pkg('list');
    assert(any(strcmp(cellfun(@(p) p.name, installed, 'UniformOutput', false), ...
                      'ricemath-uncertain')));
    resolved = which('ricemath_uncertain_mex');
    assert(strncmp(resolved, work, numel(work)), 'MEX must resolve inside the temporary prefix');
    resolved = which('ricemath.uncertain.new');
    assert(strncmp(resolved, work, numel(work)), 'wrapper must resolve inside the prefix');
    value = ricemath.uncertain.new(2, 0.5);
    assert(ricemath.uncertain.nominal(value) == 2);
    ricemath.uncertain.free(value);
    pkg('unload', 'ricemath-uncertain');
    clear ricemath_uncertain_mex;
    pkg('uninstall', 'ricemath-uncertain');
    assert(isempty(pkg('list', 'ricemath-uncertain')));
end

function text = octave_quote(text)
    % Escape a path inside a single-quoted Octave character vector.
    text = strrep(text, char(39), [char(39), char(39)]);
end

function text = shell_quote(text)
    % Quote one shell argument, including embedded single quotes.
    quote = char(39);
    text = [quote strrep(text, quote, [quote char(34) quote char(34) quote]) quote];
end

function remove_folder(folder)
    % Delete a temporary folder with its content, including on failure.
    if isfolder(folder)
        confirm_recursive_rmdir(false, 'local');
        rmdir(folder, 's');
    end
end

function listing = tree_listing(root)
    % Names of all files under matlab/ and docs/ as one cell column.
    listing = {};
    for part = {'matlab', 'docs'}
        found = dir(fullfile(root, part{1}, '**', '*'));
        found = found(~[found.isdir]);
        listing = [listing; strcat({found.folder}', '/', {found.name}')];
    end
    listing = sort(listing);
end

%!test
%! test_pkg();
