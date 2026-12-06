function test_part1()
    % TEST_PART1 Fixed-helper and generated-wrapper infrastructure checks.
    % Usage: test_part1(); inputs: none; outputs: none.
    % Errors: assertions report a violated binding contract.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(ricemath.lindblad.version(), version{1}));
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, listed] = system(['python3 -I "', generator, '" --list']);
    assert(status == 0);
    names = strsplit(strtrim(listed));
    assert(isequal(sort(names), sort(ricemath_lindblad_mex('functions'))));
    for index = 1:numel(names)
        assert(exist(fullfile(root, 'matlab', 'generated', '+ricemath', ...
                              '+lindblad', [names{index}, '.m']), 'file') == 2);
    end
    [status, skipped] = system(['python3 -I "', generator, '" --list-skipped']);
    assert(status == 0);
    excluded = {'trace_of', 'destroy', 'jump_trajectory', 'evolve_rk4_driven'};
    for index = 1:numel(excluded)
        assert(any(strcmp(strsplit(strtrim(skipped)), excluded{index})));
    end
    assert(ricemath.lindblad.error_kind(257) == 1);
    assert(strcmp(ricemath.lindblad.error_kind_name(257), 'invalid_input'));
    assert(strcmp(ricemath.lindblad.error_kind_name(255), 'unknown'));
    assert(ricemath.lindblad.error_kind(int32(-1)) == 255);
    try
        ricemath.lindblad.error_kind(NaN);
        error('test:missing_error', 'Invalid code was accepted');
    catch fault
        assert(strcmp(fault.identifier, 'ricemath:lindblad:invalid_input'));
        assert(~isempty(strfind(fault.message, 'code must be a finite int32 scalar')));
    end
end

%!test
%! test_part1();

%!test
%! % Given a name with an embedded NUL, dispatch must reject the entire name.
%! try
%!     ricemath_lindblad_mex(['version', char(0), 'other']);
%!     error('test:missing_error', 'Invalid function name was accepted');
%! catch fault
%!     assert(strcmp(fault.identifier, 'ricemath:lindblad:invalid_input'));
%! end
