function varargout = lindblad_rhs(varargin)
    % LINDBLAD_RHS Evaluate the Lindblad right-hand side for the model and state rho.
    % Usage: result = ricemath.lindblad.lindblad_rhs(d, h, jumps, rates, rho, out, work);
    % Dense single/double arrays; matrices use MATLAB row/column order.
    % Lengths are inferred; out and work are caller-sized arrays.
    % Returned outputs follow C order, excluding work and error detail.
    % Buffers are copied; tails and input arrays are preserved.
    % Single inputs select f32; scalar arrays broadcast by singleton expansion.
    % Units follow the C API (hbar=1); sizes and indices are dimensionless.
    % Errors: ricemath:lindblad:<C error kind>, with field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_lindblad_call('lindblad_rhs', [], varargin{:});
end
