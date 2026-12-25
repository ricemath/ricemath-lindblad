function failures = run_tests()
    % RUN_TESTS Run every MATLAB/Octave binding test and return its failure count.
    % Usage: failures = run_tests(); inputs: none; output: number of failed tests.
    % Errors: test infrastructure errors propagate to the caller.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    old_path = path();
    cleanup = onCleanup(@() path(old_path));
    folders = {'matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests', 'matlab/pkg'};
    for index = 1:numel(folders)
        if any(strcmp(strsplit(path(), pathsep()), folders{index}))
            rmpath(folders{index});
        end
        addpath(fullfile(root, folders{index}));
    end
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        [passed, total] = test(fullfile(files(index).folder, files(index).name), 'quiet');
        if passed < total
            printf('FAILED TEST FILE: %s passed %d of %d tests\n', files(index).name, passed, total);
            test(fullfile(files(index).folder, files(index).name), 'verbose');
        end
        failures = failures + max(total, 1) - passed;
    end
end
