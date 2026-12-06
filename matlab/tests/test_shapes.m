function test_shapes()
    % TEST_SHAPES Slice, buffer, precision and broadcast contracts.
    % Usage: test_shapes(); inputs: none; outputs: none.
    % Errors: assertions identify a violated binding contract.
    % Copyright (c) 2026 Kevin J. Rice
    out = complex(zeros(2));
    a = ricemath.lindblad.destroy(2, out);
    assert(isequal(a, [0, 1; 0, 0]));
    assert(isequal(out, zeros(2)));
    rho = [0.75, 0.125i; -0.125i, 0.25];
    assert(abs(ricemath.lindblad.trace_of(2, rho) - 1) < eps);
    [psi, norm_value] = ricemath.lindblad.normalize_ket(2, [3; 4i], zeros(2, 1));
    assert(max(abs(psi - [0.6; 0.8i])) < eps);
    assert(abs(norm_value - 5) < eps);
    result = ricemath.lindblad.thermal_state(2, [0, 1], out);
    assert(isequal(size(result), [2, 2, 1, 2]));
    first = result(:, :, 1, 1);
    assert(max(abs(first(:) - [1; 0; 0; 0])) < eps);
    test_buffers();
    test_errors();
    test_broadcast();
    test_rust_bits();
end

function test_buffers()
    % Exercise disjoint copies, oversized tails, empty slices and secondary outputs.
    tail = complex(7 * ones(6, 1), -ones(6, 1));
    result = ricemath.lindblad.create(2, tail);
    assert(isequal(result(5:6), tail(5:6)));
    assert(isequal(tail, complex(7 * ones(6, 1), -ones(6, 1))));
    result = ricemath.lindblad.coherent_ket(2, single(1i), zeros(2, 1, 'single'));
    assert(isa(result, 'single'));
    assert(max(abs(result - single([1; 1i] / sqrt(2)))) <= eps('single'));
    h = zeros(2);
    rho = [0.75, 0.125i; -0.125i, 0.25];
    work = complex(9 * ones(20, 1));
    result = ricemath.lindblad.evolve_rk4_driven(2, h, [], [], h, ...
                                                 1, rho, 0.5, 4, zeros(2), work);
    assert(max(abs(result(:) - rho(:))) < eps);
    assert(isequal(work, complex(9 * ones(20, 1))));
    [result, count] = ricemath.lindblad.jump_trajectory(2, h, [], [], ...
                                                        [0; 1], 0.5, 0.25, ...
                                                        zeros(2, 1), zeros(24, 1));
    assert(isequal(result, [0; 1]));
    assert(count == 0);
    [result, steps] = ricemath.lindblad.evolve_adaptive(2, h, [], [], rho, ...
                                                        0, 1e-6, zeros(2), zeros(48, 1));
    assert(isequal(result, rho));
    assert(steps == 0);
    [values, vectors] = ricemath.lindblad.hermitian_eigensystem(2, diag([1, 2]), ...
                                                                zeros(8, 1), ...
                                                                zeros(2, 1), zeros(2));
    assert(max(abs(values - [1; 2])) < eps);
    assert(max(abs(vectors(:) - reshape(eye(2), [], 1))) < eps);
end

function test_errors()
    % Errors must retain the C field and reason and leave supplied inputs intact.
    short = complex(7 * ones(3, 1));
    expect_error(@() ricemath.lindblad.destroy(2, short), 'invalid_input', 'out');
    assert(isequal(short, complex(7 * ones(3, 1))));
    expect_error(@() ricemath.lindblad.destroy(2.5, zeros(2)), ...
                 'invalid_input', 'size_t');
    expect_error(@() ricemath.lindblad.destroy(-1, zeros(2)), ...
                 'invalid_input', 'size_t');
    expect_error(@() ricemath.lindblad.trace_of(2, sparse(eye(2))), ...
                 'invalid_input', 'dense');
    expect_error(@() ricemath.lindblad.trace_of(2, int32(eye(2))), ...
                 'invalid_input', 'dense');
    expect_error(@() ricemath.lindblad.trace_of(2, [NaN, 0; 0, 1]), ...
                 'invalid_input', 'a');
    expect_error(@() ricemath.lindblad.normalize_ket(2, zeros(2, 1), zeros(2, 1)), ...
                 'no_value', 'zero ket');
    expect_error(@() ricemath.lindblad.complex_expm(2, eye(2), 1, zeros(2), []), ...
                 'invalid_input', 'work');
    expect_error(@() ricemath.lindblad.destroy(2), 'invalid_input', 'count');
end

function expect_error(action, kind, field)
    % Check stable error identifiers plus the field-specific C explanation.
    try
        action();
        error('test:missing_error', 'Invalid input was accepted');
    catch fault
        assert(strcmp(fault.identifier, ['ricemath:lindblad:', kind]));
        assert(~isempty(strfind(fault.message, field)));
    end
end

function test_broadcast()
    % Singleton expansion preserves scalar shape and prefixes buffer dimensions.
    result = ricemath.lindblad.bloch_state([0, 0.5], [0; 0.5], 0, zeros(2));
    assert(isequal(size(result), [2, 2, 2, 2]));
    for row = 1:2
        for col = 1:2
            scalar = ricemath.lindblad.bloch_state((col - 1) * 0.5, ...
                                                   (row - 1) * 0.5, 0, zeros(2));
            assert(isequal(result(:, :, row, col), scalar));
        end
    end
    expect_error(@() ricemath.lindblad.bloch_state(zeros(2, 2), zeros(3, 1), ...
                                                   0, zeros(2)), ...
                 'invalid_input', 'shapes');
    expect_error(@() ricemath.lindblad.thermal_state(2, [], zeros(2)), ...
                 'invalid_input', 'Empty');
end

function test_rust_bits()
    % Compare both precisions from three modules against native Rust fixture bits.
    path = getenv('RICEMATH_LINDBLAD_RESULTS');
    assert(~isempty(path), 'The gate must supply native Rust reference results');
    lines = strsplit(fileread(path), '\n');
    counts = zeros(2, 3);
    for index = 1:numel(lines)
        fields = strsplit(lines{index}, '\t');
        if numel(fields) ~= 8 || ~strcmp(fields{1}, 'R') || ~strcmp(fields{7}, '0')
            continue
        end
        operation = str2double(fields{3});
        if ~any(operation == [9, 10, 11, 17, 18, 19, 20, 21, 37])
            continue
        end
        args = decode_bits(fields{5});
        expected = decode_bits(fields{6});
        precision = 1 + strcmp(fields{2}, 'f32');
        if precision == 2
            args = single(args);
        end
        [actual, module] = reference_call(operation, args);
        actual = double(actual);
        % MATLAB may discard the sign of an all-zero imaginary component.
        actual(actual == 0) = 0;
        expected(expected == 0) = 0;
        assert(isequal(typecast(actual(:), 'uint64'), typecast(expected(:), 'uint64')), ...
               ['Rust bit mismatch: ', fields{4}]);
        counts(precision, module) = counts(precision, module) + 1;
    end
    assert(all(counts(:) > 0));
end

function values = decode_bits(text)
    % Decode binary64 hex strings without decimal rounding or fixture literals.
    words = strsplit(text, ';');
    values = hex2num(char(words));
end

function [result, module] = reference_call(operation, args)
    % Translate the selected Rust ABI inputs to MATLAB's matrix-shaped inputs.
    names = {'trace_of', 'hermiticity_defect', 'purity_of'};
    if operation >= 9 && operation <= 11
        d = double(args(1));
        matrix = reshape(complex(args(2:2:end), args(3:2:end)), d, d).';
        value = feval(['ricemath.lindblad.', names{operation - 8}], d, matrix);
        result = value;
        if operation == 9
            result = [real(value); imag(value)];
        end
        module = 1;
    elseif operation == 37
        out = zeros(2, 'like', args);
        value = ricemath.lindblad.driven_qubit_steady_state(args(1), args(2), ...
                                                            args(3), args(4), out);
        result = interleaved(value);
        module = 3;
    else
        names = {'destroy', 'create', 'number_operator', 'thermal_state', 'coherent_ket'};
        d = double(args(1));
        inputs = {d};
        if operation == 20
            inputs{end + 1} = args(2);
        elseif operation == 21
            inputs{end + 1} = complex(args(2), args(3));
        end
        shape = [d, d];
        if operation == 21
            shape = [d, 1];
        end
        inputs{end + 1} = zeros(shape, 'like', args);
        value = feval(['ricemath.lindblad.', names{operation - 16}], inputs{:});
        result = interleaved(value);
        module = 2;
    end
end

function result = interleaved(value)
    % Return real/imaginary pairs in the core's row-major matrix order.
    value = reshape(value.', [], 1);
    result = reshape([real(value), imag(value)].', [], 1);
end

%!test
%! test_shapes();
