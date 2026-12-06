function varargout = ricemath_lindblad_call(name, positions, varargin)
    % RICEMATH_LINDBLAD_CALL Dispatch and broadcast scalar numeric parameters.
    % Usage: result = ricemath_lindblad_call(name, scalar_positions, ...).
    % Inputs: name, scalar parameter positions, and C inputs without lengths.
    % Outputs: copied C outputs; buffer dimensions precede broadcast dimensions.
    % Errors: ricemath:lindblad:invalid_input or the C error kind.
    % Copyright (c) 2026 Kevin J. Rice
    if isempty(positions) || numel(varargin) < max(positions)
        [varargout{1:nargout}] = ricemath_lindblad_mex(name, varargin{:});
        return
    end
    shape = 0;
    for index = positions
        value = varargin{index};
        if ~isnumeric(value) || issparse(value)
            error('ricemath:lindblad:invalid_input', 'Expected dense numeric scalars');
        end
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch
            error('ricemath:lindblad:invalid_input', 'Scalar broadcast shapes disagree');
        end
    end
    if isscalar(shape)
        [varargout{1:nargout}] = ricemath_lindblad_mex(name, varargin{:});
        return
    end
    expanded = varargin;
    for index = positions
        expanded{index} = bsxfun(@plus, zeros(size(shape), 'like', varargin{index}), ...
                                varargin{index});
    end
    results = cell(nargout, numel(shape));
    for sample = 1:numel(shape)
        args = varargin;
        for index = positions
            args{index} = expanded{index}(sample);
        end
        [results{:, sample}] = ricemath_lindblad_mex(name, args{:});
    end
    for index = 1:nargout
        if isempty(shape)
            error('ricemath:lindblad:invalid_input', 'Empty scalar broadcasts are unsupported');
        end
        value = results{index, 1};
        prefix = size(value);
        if isscalar(value)
            prefix = [];
        end
        joined = cat(numel(prefix) + 1, results{index, :});
        varargout{index} = reshape(joined, [prefix, size(shape)]);
    end
end
