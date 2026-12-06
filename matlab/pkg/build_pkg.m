function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG Write ricemath-uncertain-<version>.tar.gz for pkg install under out_dir.
    % The staging folder and the tarball go under out_dir; the source tree is only read.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    matlab_dir = fileparts(here);
    root = fileparts(matlab_dir);
    fields = regexp(fileread(fullfile(here, 'DESCRIPTION')), ...
                    '^Version:\s*(\S+)', 'tokens', 'lineanchors', 'once');
    version = fields{1};
    name = ['ricemath-uncertain-' version];
    stage = fullfile(out_dir, name);
    inst = fullfile(stage, 'inst');
    mkdir(inst);
    copy_into(fullfile(matlab_dir, 'src', '*.m'), inst);
    copy_into(fullfile(matlab_dir, 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copy_into(mex_file, inst);
    copy_into(fullfile(here, 'DESCRIPTION'), stage);
    copy_into(fullfile(root, 'LICENSE-MIT'), stage);
    copy_into(fullfile(root, 'LICENSE-APACHE'), stage);
    copy_into(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    write_index(fullfile(stage, 'INDEX'), mex_file);
    tar_file = fullfile(out_dir, [name '.tar']);
    tar(tar_file, name, out_dir);
    gzip(tar_file, out_dir);
    delete(tar_file);
    tarball = fullfile(out_dir, [name '.tar.gz']);
end

function copy_into(source, target)
    % Copy a file, a glob or a folder; for a folder target is the new folder path.
    if isfolder(source)
        mkdir(target);
        [ok, message] = copyfile(fullfile(source, '*'), target);
    else
        mkdir(target);
        [ok, message] = copyfile(source, target);
    end
    assert(ok, 'build_pkg: cannot copy %s: %s', source, message);
end

function write_index(file, mex_file)
    % Write the INDEX file from the function list of the gateway.
    old_path = addpath(fileparts(mex_file));
    restore = onCleanup(@() path(old_path));
    names = ricemath_uncertain_mex('functions');
    lines = [{'ricemath-uncertain >> Uncertainty propagation'; 'Functions'}; ...
             strcat({' ricemath.uncertain.'}, names)];
    handle = fopen(file, 'w');
    assert(handle > 0, 'build_pkg: cannot write %s', file);
    closer = onCleanup(@() fclose(handle));
    fprintf(handle, '%s\n', lines{:});
    clear closer restore;
end
