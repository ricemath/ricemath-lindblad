function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG Write the Octave package ricemath-lindblad-<version>.tar.gz.
    % Usage: tarball = build_pkg(out_dir, mex_file); inputs: output folder, MEX file path.
    % Output: the path of the tarball; the staging folder is under out_dir, never in the tree.
    % Errors: a missing input file or a failed command raises an error.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    pkg_dir = fullfile(root, 'matlab', 'pkg');
    if exist(mex_file, 'file') ~= 2 && exist(mex_file, 'file') ~= 3
        error('build_pkg:no_mex', 'MEX file not found: %s', mex_file);
    end
    text = fileread(fullfile(pkg_dir, 'DESCRIPTION'));
    version = regexp(text, 'Version:\s*(\S+)', 'tokens', 'once');
    name = ['ricemath-lindblad-', version{1}];
    staging = fullfile(out_dir, 'staging');
    target = fullfile(staging, name);
    inst = fullfile(target, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(pkg_dir, 'DESCRIPTION'), target);
    copyfile(fullfile(root, 'LICENSE-MIT'), target);
    copyfile(fullfile(root, 'LICENSE-APACHE'), target);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(target, 'COPYING'));
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, listed] = system(['python3 -I "', generator, '" --list']);
    if status ~= 0
        error('build_pkg:list', 'Function list failed: %s', listed);
    end
    names = strsplit(strtrim(listed));
    lines = [{'>> ricemath.lindblad'}, strcat({'ricemath.lindblad.'}, names)];
    handle = fopen(fullfile(target, 'INDEX'), 'w');
    fprintf(handle, '%s\n', lines{:});
    fclose(handle);
    tar_file = fullfile(out_dir, [name, '.tar']);
    tar(tar_file, name, staging);
    gzip(tar_file, out_dir);
    delete(tar_file);
    tarball = fullfile(out_dir, [name, '.tar.gz']);
end
