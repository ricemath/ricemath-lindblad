function test_pkg()
    % TEST_PKG Build, install, load and remove the Octave package in temporary folders.
    % Usage: test_pkg(); inputs: none; outputs: none.
    % Errors: assertions report a failed build, install or load.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    mex_file = which('ricemath_lindblad_mex');
    assert(~isempty(mex_file) && exist(mex_file, 'file') ~= 0);
    before = dir_listing(root);
    out_dir = tempname();
    prefix = tempname();
    list_file = [tempname(), '.list'];
    old_path = path();
    [old_prefix, old_arch] = pkg('prefix');
    old_list = pkg('local_list');
    cleanup = onCleanup(@() restore(out_dir, prefix, list_file, old_path, old_prefix, ...
                                    old_arch, old_list));
    mkdir(out_dir);
    mkdir(prefix);
    tarball = build_pkg(out_dir, mex_file);
    assert(exist(tarball, 'file') == 2);
    assert(strcmp(tarball, fullfile(out_dir, 'ricemath-lindblad-0.1.0.tar.gz')));
    pkg('prefix', prefix, prefix);
    pkg('local_list', list_file);
    evalc('pkg(''install'', ''-local'', tarball)');
    evalc('pkg(''load'', ''ricemath-lindblad'')');
    assert(strcmp(ricemath.lindblad.version(), '0.1.0'));
    evalc('pkg(''unload'', ''ricemath-lindblad'')');
    evalc('pkg(''uninstall'', ''ricemath-lindblad'')');
    after = dir_listing(root);
    assert(~isempty(before) && strcmp(before, after));
end

function names = dir_listing(root)
    [status, names] = system(['cd "', root, ...
                              '" && find matlab -type f -printf "%p %s %T@\n" | sort']);
    assert(status == 0);
end

function restore(out_dir, prefix, list_file, old_path, old_prefix, old_arch, old_list)
    path(old_path);
    try
        pkg('prefix', old_prefix, old_arch);
        pkg('local_list', old_list);
    catch
        % The default package folders of this host may not exist; keep the session as is.
    end
    for target = {out_dir, prefix}
        if exist(target{1}, 'dir') == 7
            confirm_recursive_rmdir(false, 'local');
            rmdir(target{1}, 's');
        end
    end
    if exist(list_file, 'file') == 2
        delete(list_file);
    end
end

%!test
%! test_pkg();
