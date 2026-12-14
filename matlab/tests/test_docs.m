function test_docs()
    % TEST_DOCS Keep docs/matlab.md equal to the example, its output and the function list.
    % Usage: test_docs(); inputs: none; outputs: none.
    % Errors: assertions name the first output line that differs from the document.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    document = fileread(fullfile(root, 'docs', 'matlab.md'));
    script_file = fullfile(root, 'matlab', 'examples', 'example.m');
    script = strtrim(fileread(script_file));
    block = regexp(document, '```matlab\n(% EXAMPLE.*?)\n```', 'tokens', 'once');
    assert(~isempty(block) && strcmp(strtrim(block{1}), script), ...
           'The matlab block of docs/matlab.md differs from matlab/examples/example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(document, [marker, '\n```text\n(.*?)\n```'], 'tokens', 'once');
    assert(~isempty(expected), 'The expected output block is missing');
    actual = strtrim(evalc('run(script_file)'));
    want = strsplit(expected{1}, "\n");
    got = strsplit(actual, "\n");
    for index = 1:max(numel(want), numel(got))
        left = '';
        right = '';
        if index <= numel(want)
            left = want{index};
        end
        if index <= numel(got)
            right = got{index};
        end
        assert(strcmp(left, right), 'Output line %d differs: document "%s", example "%s"', ...
               index, left, right);
    end
    pattern = ['  ```matlab\n(.*?)\n  ```\n\n  ```text\n  (.*?)\n  ```'];
    pairs = regexp(document, pattern, 'tokens');
    assert(numel(pairs) == 44, 'Each public function needs one example');
    for index = 1:numel(pairs)
        code = strrep(pairs{index}{1}, "\n  ", "\n");
        code = regexprep(code, '^  ', '');
        shown = strtrim(evalc(code));
        assert(strcmp(shown, strtrim(strrep(pairs{index}{2}, "\n  ", "\n"))), ...
               'Example %d prints "%s", the document shows "%s"', index, shown, pairs{index}{2});
    end
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, listed] = system(['python3 -I "', generator, '" --list']);
    assert(status == 0);
    names = strsplit(strtrim(listed));
    sections = regexp(document, '### `([^`]+)`\n(.*?)(?=\n### |\n## )', 'tokens');
    for index = 1:numel(sections)
        assert(~isempty(regexp(sections{index}{2}, pattern, 'once')), ...
               'Function %s needs a checked example', sections{index}{1});
    end
    for index = 1:numel(names)
        assert(~isempty(strfind(document, ['`ricemath.lindblad.', names{index}, '('])), ...
               'The document does not name %s', names{index});
    end
end

%!test
%! test_docs();
