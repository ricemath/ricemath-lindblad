function result = error_kind_name(varargin)
    % ERROR_KIND_NAME Return a static null-terminated kind name.
    % Usage: result = ricemath.lindblad.error_kind_name(code);
    % Inputs: code: finite int32 scalar (dimensionless).
    % Output: character vector.
    % Errors: ricemath:lindblad:invalid_input for invalid arguments.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_lindblad_call('error_kind_name', varargin{:});
end
