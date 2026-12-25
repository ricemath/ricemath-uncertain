function failures = run_tests()
    % RUN_TESTS Run every MATLAB/Octave test function file.
    % Returns the number of failed or missing tests.
    % A file with failed tests is named in the log, then run again verbosely.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        path = fullfile(files(index).folder, files(index).name);
        [passed, total] = test(path, 'quiet');
        failures = failures + total - passed + (total == 0);
        if passed < total
            printf('run_tests: %s: %d of %d tests passed\n', files(index).name, passed, total);
            test(path, 'verbose');
        end
    end
end
