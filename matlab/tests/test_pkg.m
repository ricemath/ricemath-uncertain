function test_pkg()
    % TEST_PKG Build the Octave package, install it under a temporary prefix and call it.
    % Nothing is written into the source tree; the temporary folders go away on exit.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    mex_file = which('ricemath_uncertain_mex');
    assert(~isempty(mex_file), 'the MEX file must be on the path');
    before = tree_listing(root);
    work = tempname();
    folder_guard = onCleanup(@() remove_folder(work));
    tarball = build_pkg(work, mex_file);
    assert(exist(tarball, 'file') == 2);
    [old_prefix, old_arch] = pkg('prefix');
    old_list = pkg('local_list');
    pkg_guard = onCleanup(@() restore_pkg(old_prefix, old_arch, old_list));
    pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'octave_packages'));
    pkg('install', '-local', tarball);
    pkg('load', 'ricemath-uncertain');
    installed = pkg('list');
    assert(any(strcmp(cellfun(@(p) p.name, installed, 'UniformOutput', false), ...
                      'ricemath-uncertain')));
    value = ricemath.uncertain.new(2, 0.5);
    assert(ricemath.uncertain.nominal(value) == 2);
    ricemath.uncertain.free(value);
    pkg('unload', 'ricemath-uncertain');
    pkg('uninstall', 'ricemath-uncertain');
    clear pkg_guard folder_guard;
    assert(isequal(before, tree_listing(root)), 'the source tree changed');
end

function restore_pkg(prefix, arch, list)
    % Put the package settings of the user back.
    pkg('prefix', prefix, arch);
    pkg('local_list', list);
end

function remove_folder(folder)
    % Delete a temporary folder with its content.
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
        listing = [listing; strcat({found.folder}', '/', {found.name}')]; %#ok<AGROW>
    end
    listing = sort(listing);
end

%!test
%! test_pkg();
