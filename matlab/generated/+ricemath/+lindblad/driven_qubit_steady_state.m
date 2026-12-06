function varargout = driven_qubit_steady_state(varargin)
    % DRIVEN_QUBIT_STEADY_STATE Call core driven_qubit_steady_state; output tails are untouched.
    % Usage: result = ricemath.lindblad.driven_qubit_steady_state(omega_rabi, detuning, gamma1, gamma_phi, out);
    % Dense single/double arrays; matrices use MATLAB row/column order.
    % Lengths are inferred; out and work are caller-sized arrays.
    % Returned outputs follow C order, excluding work and error detail.
    % Buffers are copied; tails and input arrays are preserved.
    % Single inputs select f32; scalar arrays broadcast by singleton expansion.
    % Units follow the C API (hbar=1); sizes and indices are dimensionless.
    % Errors: ricemath:lindblad:<C error kind>, with field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_lindblad_call('driven_qubit_steady_state', [1 2 3 4], varargin{:});
end
