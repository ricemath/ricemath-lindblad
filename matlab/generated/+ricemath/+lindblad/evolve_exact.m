function varargout = evolve_exact(varargin)
    % EVOLVE_EXACT Call core evolve_exact; scratch is caller-owned and outputs are written on success.
    % Usage: result = ricemath.lindblad.evolve_exact(d, h, jumps, rates, rho0, t, out, work);
    % Dense single/double arrays; matrices use MATLAB row/column order.
    % Lengths are inferred; out and work are caller-sized arrays.
    % Returned outputs follow C order, excluding work and error detail.
    % Buffers are copied; tails and input arrays are preserved.
    % Single inputs select f32; scalar arrays broadcast by singleton expansion.
    % Units follow the C API (hbar=1); sizes and indices are dimensionless.
    % Errors: ricemath:lindblad:<C error kind>, with field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_lindblad_call('evolve_exact', [6], varargin{:});
end
