function varargout = evolve_adaptive(varargin)
    % EVOLVE_ADAPTIVE Integrate rho0 to time t with step control; steps gets the accepted step count.
    % Usage: result = ricemath.lindblad.evolve_adaptive(d, h, jumps, rates, rho0, t, tol, out, work);
    % Dense single/double arrays; matrices use MATLAB row/column order.
    % Lengths are inferred; out and work are caller-sized arrays.
    % Returned outputs follow C order, excluding work and error detail.
    % Buffers are copied; tails and input arrays are preserved.
    % Single inputs select f32; scalar arrays broadcast by singleton expansion.
    % Units follow the C API (hbar=1); sizes and indices are dimensionless.
    % Errors: ricemath:lindblad:<C error kind>, with field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_lindblad_call('evolve_adaptive', [6 7], varargin{:});
end
