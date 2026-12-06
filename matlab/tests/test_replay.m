function test_replay()
    % TEST_REPLAY Compare every native transport row through public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_LINDBLAD_RESULTS');
    assert(~isempty(path), 'RICEMATH_LINDBLAD_RESULTS must name native fixture results');
    lines = strsplit(strtrim(fileread(path)), '\n');
    ending = regexp(lines{end}, '^END (\d+)$', 'tokens', 'once');
    assert(~isempty(ending) && numel(lines) - 1 == str2double(ending{1}), 'END count');
    names = ricemath_lindblad_mex('functions');
    names = names(4:end);
    seen = false(2, numel(names));
    ids = cell(1, numel(lines) - 1);
    differences = 0;
    for line = 1:numel(lines) - 1
        fields = strsplit(lines{line}, '\t');
        assert(numel(fields) == 8 && strcmp(fields{1}, 'R'), 'Malformed R line');
        precision = find(strcmp(fields{2}, {'f64', 'f32'}));
        operation = str2double(fields{3});
        assert(isscalar(precision) && operation >= 0 && operation < numel(names));
        seen(precision, operation + 1) = true;
        ids{line} = fields{4};
        args = decode(fields{5});
        if precision == 2
            args = single(args);
        end
        [actual, fault] = replay_call(operation, names{operation + 1}, args);
        status = 0;
        field = '-';
        if ~isempty(fault)
            status = fault.status;
            if isfield(fault, 'field')
                field = fault.field;
            end
        end
        if ~strcmp(encode(actual), fields{6}) || status ~= str2double(fields{7}) || ...
                ~strcmp(field, fields{8})
            differences = differences + 1;
            if differences <= 10
                fprintf('line %d %s: status %d/%s field %s/%s bits %s/%s\n', ...
                        line, names{operation + 1}, status, fields{7}, field, fields{8}, ...
                        encode(actual), fields{6});
            end
        end
    end
    fprintf('MATLAB replay: %d rows, %d functions per precision, %d differences\n', ...
            numel(ids), numel(names), differences);
    assert(numel(unique(ids)) == numel(ids), 'Duplicate fixture id');
    assert(all(seen(:)), 'Missing bound function');
    assert(differences == 0, 'Native fixture differences');
end

function values = decode(text)
    % A dash denotes an absent buffer, never a hexadecimal word.
    values = [];
    if ~strcmp(text, '-')
        words = strsplit(text, ';');
        assert(all(cellfun(@(s) ~isempty(regexp(s, '^[0-9a-f]{16}$', 'once')), words)));
        values = hex2num(char(words));
    end
end

function text = encode(values)
    % Compare transported doubles by bits, including signed zero and NaNs.
    text = '-';
    if ~isempty(values)
        text = strjoin(cellstr(num2hex(double(values(:)))), ';');
    end
end

function [values, fault] = replay_call(operation, name, data)
    % Decode the numbered transport layout, then supply caller-owned buffers.
    layouts = {'icr', 'mv', 'm', 'm', 'mcrr', 'iv', 'mv', 'miv', 'icv', ...
               'iv', 'iv', 'iv', 'iv', 'iv', 'icv', 'iv', 'icv', 'i', 'i', 'i', ...
               'ir', 'iz', 'i', 'i', 'i', 'i', 'i', 'mr', 'mcr', 'mcccr', ...
               'mcccri', 'mcri', 'mcrcri', 'm', 'mcr', 'mcru', 'rrrcr', ...
               'rrrr', 'rrrrcr', 'v', 'rrr'};
    args = {};
    rest = data;
    for token = layouts{operation + 1}
        [value, rest] = consume(token, rest);
        if token == 'm'
            args = [args, value];
        else
            args{end + 1} = value;
        end
    end
    assert(isempty(rest), 'Unused transport arguments');
    args = buffers(operation, args, data);
    paired = any(operation == [4, 5, 6, 15, 34, 35]);
    outputs = cell(1, 2 + paired);
    [outputs{:}] = feval(['ricemath.lindblad.', name], args{:});
    fault = outputs{end};
    values = [];
    if ~isempty(fault)
        return
    end
    if paired && operation ~= 15
        values = double(outputs{2});
    end
    real_result = any(operation == [6, 10, 11, 12, 13, 14, 15, 16, 39]);
    values = [values(:); flatten(outputs{1}, ~real_result)];
    if operation == 15
        values = [values; flatten(outputs{2}, true)];
    end
end

function values = flatten(value, complex_result)
    % Convert MATLAB column order to the core's row order without arithmetic.
    re = reshape(real(value).', [], 1);
    values = double(re);
    if complex_result
        im = reshape(imag(value).', [], 1);
        values = double(reshape([re, im].', [], 1));
    end
end

function [value, rest] = consume(token, data)
    % Counts stay double; numerical arrays retain the selected precision.
    if token == 'm'
        [d, rest] = consume('i', data);
        [h, rest] = consume('c', rest);
        [jumps, rest] = consume('c', rest);
        count = double(rest(1));
        value = {d, h, jumps, rest(2:count + 1)};
        rest = rest(count + 2:end);
        return
    end
    count = 1;
    if token == 'c'
        count = 2 * double(data(1));
        data = data(2:end);
    elseif any(token == 'vu')
        count = numel(data);
    elseif token == 'z'
        count = 2;
    end
    value = data(1:count);
    rest = data(count + 1:end);
    if any(token == 'cvz')
        value = complex(value(1:2:end), value(2:2:end));
    elseif token == 'i'
        value = double(value);
    end
end

function args = buffers(operation, args, data)
    % Match the native ABI's derived output and workspace lengths exactly.
    d = double(data(1));
    n = 0;
    if d >= 1 && d <= 16
        n = d * d;
    end
    z = @(count) zeros(count, 1, 'like', data);
    if operation <= 26
        args = basic_buffers(operation, args, data, n, d);
        return
    end
    out = n;
    work = -1;
    switch operation
        case {27, 28}
            work = 4 * n * n;
            if operation == 27
                out = n * n;
            end
        case {29, 30}
            work = 4 * n * n + 2 * n;
            if operation == 29
                args{end + 1} = z(work);
                return
            end
            out = double(args{end});
            args(end) = [];
        case {31, 32}
            work = 5 * n;
        case 33
            work = n * n + n;
        case {34, 35}
            out = min(n, d);
            work = 5 * n;
        case {36, 37, 38, 40}
            out = 4;
        case 39
            out = 3;
    end
    args{end + 1} = z(out);
    if work >= 0
        args{end + 1} = z(work);
    end
end

function args = basic_buffers(operation, args, data, n, d)
    % Size the non-evolution operations separately from model evolution.
    z = @(count) zeros(count, 1, 'like', data);
    out = n;
    work = -1;
    switch operation
        case 0
            out = 0;
            if d >= 1 && d <= 256
                out = d * d;
            end
            work = 2 * out;
        case 1
            work = 2 * n;
        case 2
            out = n * n;
            work = n;
        case 4
            work = 12 * n;
        case {5, 7, 21}
            out = min(n, d);
        case 6
            out = numel(args{4});
        case {8, 9, 10, 11}
            return
        case {12, 13, 14, 15, 16}
            args = observation_buffers(operation, args, z, n, d);
            return
    end
    args{end + 1} = z(out);
    if work >= 0
        args{end + 1} = z(work);
    end
end

function args = observation_buffers(operation, args, z, n, d)
    % Eigenvalue and eigensystem calls have distinct C output ordering.
    work = z(12 * n + 4 * d);
    if operation == 12
        args = [args, {z(min(n, d)), work}];
    elseif operation == 15
        args = [args, {work, z(min(n, d)), z(n)}];
    else
        args{end + 1} = work;
    end
end

%!test
%! test_replay();

%!test
%! % Given no results path, replay must report the missing variable.
%! saved = getenv('RICEMATH_LINDBLAD_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_LINDBLAD_RESULTS', '');
%!     fail('test_replay()', 'RICEMATH_LINDBLAD_RESULTS');
%! unwind_protect_cleanup
%!     setenv('RICEMATH_LINDBLAD_RESULTS', saved);
%! end_unwind_protect
