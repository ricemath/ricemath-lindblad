function failures = run_tests()
    % RUN_TESTS Run every MATLAB/Octave binding test and return its failure count.
    % Usage: failures = run_tests(); inputs: none; output: number of failed tests.
    % Errors: test infrastructure errors propagate to the caller.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    old_path = path();
    cleanup = onCleanup(@() path(old_path));
    addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fullfile(root, 'target', 'matlab'), fullfile(root, 'matlab', 'tests'), ...
            fullfile(root, 'matlab', 'pkg'));
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        [passed, total] = test(fullfile(files(index).folder, files(index).name), 'quiet');
        failures = failures + max(total, 1) - passed;
    end
end
