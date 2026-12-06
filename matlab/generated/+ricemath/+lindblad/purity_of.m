function varargout = purity_of(varargin)
    % PURITY_OF Write the purity Re Tr(rho rho).
    % Usage: result = ricemath.lindblad.purity_of(d, rho);
    % Dense single/double arrays; matrices use MATLAB row/column order.
    % Lengths are inferred; out and work are caller-sized arrays.
    % Returned outputs follow C order, excluding work and error detail.
    % Buffers are copied; tails and input arrays are preserved.
    % Single inputs select f32; scalar arrays broadcast by singleton expansion.
    % Units follow the C API (hbar=1); sizes and indices are dimensionless.
    % Errors: ricemath:lindblad:<C error kind>, with field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_lindblad_call('purity_of', [], varargin{:});
end
