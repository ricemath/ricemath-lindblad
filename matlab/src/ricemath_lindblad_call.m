function result = ricemath_lindblad_call(name, varargin)
    % RICEMATH_LINDBLAD_CALL Dispatch a generated wrapper to the MEX gateway.
    % Usage: result = ricemath_lindblad_call(name, ...).
    % Inputs: name, a helper name; remaining inputs use the helper's units.
    % Output: the C helper result. Errors: ricemath:lindblad:invalid_input.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_lindblad_mex(name, varargin{:});
end
