function failures = run_tests()
    % RUN_TESTS Run every MATLAB/Octave test function file.
    % Returns the number of failed or missing tests.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        [passed, total] = test(fullfile(files(index).folder, files(index).name), 'quiet');
        failures = failures + total - passed + (total == 0);
    end
end
