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
    assert(max(abs(result(:, :, 1, 1)(:) - [1; 0; 0; 0])) < eps);
end

%!test
%! test_shapes();
