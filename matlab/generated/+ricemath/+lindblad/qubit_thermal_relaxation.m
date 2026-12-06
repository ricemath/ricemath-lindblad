function varargout = qubit_thermal_relaxation(varargin)
    % QUBIT_THERMAL_RELAXATION Call core qubit_thermal_relaxation; output tails are untouched.
    % Usage: result = ricemath.lindblad.qubit_thermal_relaxation(gamma1, nbar, gamma_phi, omega, rho0, t, out);
    % Dense single/double arrays; matrices use MATLAB row/column order.
    % Lengths are inferred; out and work are caller-sized arrays.
    % Returned outputs follow C order, excluding work and error detail.
    % Buffers are copied; tails and input arrays are preserved.
    % Single inputs select f32; scalar arrays broadcast by singleton expansion.
    % Units follow the C API (hbar=1); sizes and indices are dimensionless.
    % Errors: ricemath:lindblad:<C error kind>, with field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_lindblad_call('qubit_thermal_relaxation', [1 2 3 4 6], varargin{:});
end
