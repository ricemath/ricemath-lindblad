function result = error_kind(varargin)
    % ERROR_KIND Return the low-byte error kind.
    % Usage: result = ricemath.lindblad.error_kind(code);
    % Inputs: code: finite int32 scalar (dimensionless).
    % Output: double error kind.
    % Errors: ricemath:lindblad:invalid_input for invalid arguments.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_lindblad_call('error_kind', varargin{:});
end
