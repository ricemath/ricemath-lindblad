function result = error_kind_name(varargin)
    % ERROR_KIND_NAME Return a static null-terminated kind name.
    % Usage: result = ricemath.lindblad.error_kind_name(code);
    % Dense single/double arrays; matrices use MATLAB row/column order.
    % Lengths are inferred; out and work are caller-sized arrays.
    % Returned outputs follow C order, excluding work and error detail.
    % Buffers are copied; tails and input arrays are preserved.
    % Single inputs select f32; scalar arrays broadcast by singleton expansion.
    % Units follow the C API (hbar=1); sizes and indices are dimensionless.
    % Errors: ricemath:lindblad:<C error kind>, with field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_lindblad_call('error_kind_name', [], varargin{:});
end
