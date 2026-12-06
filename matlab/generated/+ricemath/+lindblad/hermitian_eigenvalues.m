function varargout = hermitian_eigenvalues(varargin)
    % HERMITIAN_EIGENVALUES Write the d ascending eigenvalues of a Hermitian matrix.
    % Usage: result = ricemath.lindblad.hermitian_eigenvalues(d, a, out, work);
    % Dense single/double arrays; matrices use MATLAB row/column order.
    % Lengths are inferred; out and work are caller-sized arrays.
    % Returned outputs follow C order, excluding work and error detail.
    % Buffers are copied; tails and input arrays are preserved.
    % Single inputs select f32; scalar arrays broadcast by singleton expansion.
    % Units follow the C API (hbar=1); sizes and indices are dimensionless.
    % Errors: ricemath:lindblad:<C error kind>, with field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_lindblad_call('hermitian_eigenvalues', [], varargin{:});
end
