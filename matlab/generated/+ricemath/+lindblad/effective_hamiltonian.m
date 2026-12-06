function varargout = effective_hamiltonian(varargin)
    % EFFECTIVE_HAMILTONIAN Write the effective non-Hermitian Hamiltonian of the model.
    % Usage: result = ricemath.lindblad.effective_hamiltonian(d, h, jumps, rates, out);
    % Dense single/double arrays; matrices use MATLAB row/column order.
    % Lengths are inferred; out and work are caller-sized arrays.
    % Returned outputs follow C order, excluding work and error detail.
    % Buffers are copied; tails and input arrays are preserved.
    % Single inputs select f32; scalar arrays broadcast by singleton expansion.
    % Units follow the C API (hbar=1); sizes and indices are dimensionless.
    % Errors: ricemath:lindblad:<C error kind>, with field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_lindblad_call('effective_hamiltonian', [], varargin{:});
end
