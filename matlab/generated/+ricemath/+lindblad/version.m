function result = version(varargin)
    % VERSION Return the static null-terminated core version.
    % Usage: result = ricemath.lindblad.version();
    % Inputs: none.
    % Output: character vector.
    % Errors: ricemath:lindblad:invalid_input for invalid arguments.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_lindblad_call('version', varargin{:});
end
