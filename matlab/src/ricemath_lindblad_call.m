function varargout = ricemath_lindblad_call(name, positions, varargin)
    % RICEMATH_LINDBLAD_CALL Dispatch and broadcast scalar numeric parameters.
    % Usage: result = ricemath_lindblad_call(name, scalar_positions, ...).
    % Inputs: name, scalar parameter positions, and C inputs without lengths.
    % Outputs: copied C outputs; buffer dimensions precede broadcast dimensions.
    % Errors: ricemath:lindblad:invalid_input or the C error kind.
    % Copyright (c) 2026 Kevin J. Rice
    if isempty(positions) || numel(varargin) < max(positions)
        [varargout{1:nargout}] = invoke(name, varargin{:});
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
        [varargout{1:nargout}] = invoke(name, varargin{:});
        return
    end
    if isempty(shape)
        error('ricemath:lindblad:invalid_input', 'Empty scalar broadcasts are unsupported');
    end
    results = cell(nargout, numel(shape));
    for index = positions
        varargin{index} = bsxfun(@plus, zeros(size(shape), 'like', varargin{index}), ...
                                 varargin{index});
    end
    for sample = 1:numel(shape)
        args = varargin;
        for index = positions
            args{index} = varargin{index}(sample);
        end
        [results{:, sample}] = invoke(name, args{:});
        if isstruct(results{end, sample})
            varargout = cell(1, nargout);
            varargout{end} = results{end, sample};
            return
        end
    end
    varargout = join_results(results, shape);
end

function values = join_results(results, shape)
    % Assemble each numerical output while preserving the optional error slot.
    values = cell(1, size(results, 1));
    for index = 1:size(results, 1)
        if all(cellfun(@isempty, results(index, :)))
            values{index} = [];
            continue
        end
        prefix = size(results{index, 1});
        if isscalar(results{index, 1})
            prefix = [];
        end
        joined = cat(numel(prefix) + 1, results{index, :});
        values{index} = reshape(joined, [prefix, size(shape)]);
    end
end

function varargout = invoke(name, varargin)
    % Append the optional error output after all existing numerical outputs.
    paired = {'evolve_adaptive', 'normalize_ket', 'jump_probabilities', ...
              'hermitian_eigensystem', 'no_jump_evolve', 'jump_trajectory'};
    outputs = 1 + any(strcmp(name, paired));
    returned_error = nargout == outputs + 1;
    count = nargout - returned_error;
    varargout = cell(1, nargout);
    [varargin, shape] = preserve_complex(name, varargin);
    try
        [varargout{1:count}] = ricemath_lindblad_mex(name, varargin{:});
        if ~isempty(shape) && count > 0
            re = real(varargout{1});
            im = imag(varargout{1});
            order = [2, 1, 3:numel(shape)];
            dims = shape(order);
            varargout{1} = complex(permute(reshape(re(1:prod(shape)), dims), order), ...
                                   permute(reshape(im(1:prod(shape)), dims), order));
        end
    catch fault
        detail = parse_fault(fault);
        if isempty(detail)
            rethrow(fault);
        end
        if ~returned_error
            error(fault.identifier, '%s', detail.message);
        end
        varargout{end} = detail;
    end
end

function detail = parse_fault(fault)
    % Decode only the gateway's C-status envelope; host validation still throws.
    pattern = ['^([^:]*: )(.*) \(code=(-?\d+), set=(\d+), expected=(\d+), ', ...
               'found=(\d+), index=(\d+), expected_value=([^,]+), found_value=([^)]*)\)$'];
    message = regexprep(fault.message, '^ricemath_lindblad_mex: ', '');
    parts = regexp(message, pattern, 'tokens', 'once');
    detail = [];
    if isempty(parts)
        return
    end
    kind = ricemath_lindblad_mex('error_kind_name', str2double(parts{3}));
    field = strtrim(parts{1}(1:end - 2));
    message = ['no value: ', parts{2}];
    if strcmp(kind, 'invalid_input')
        message = ['invalid input ', field, ': ', parts{2}];
    end
    detail = struct('status', str2double(parts{3}), 'kind_name', kind, ...
                    'message', message, 'reason', parts{2});
    if ~isempty(field)
        detail.field = field;
    end
    names = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for index = 1:numel(names)
        if bitget(uint32(str2double(parts{4})), index)
            detail.(names{index}) = str2double(parts{index + 4});
        end
    end
end

function [args, shape] = preserve_complex(name, args)
    % Octave economizes all-zero MEX imaginary arrays, losing negative zeros.
    % A nonzero unused output tail keeps complex storage across that boundary.
    shape = [];
    names = {'steady_state', 'driven_qubit_steady_state', ...
             'qubit_thermal_relaxation', 'qubit_relaxation', 'bloch_state'};
    positions = [5, 5, 7, 6, 4];
    selected = find(strcmp(name, names));
    if isempty(selected) || numel(args) < positions(selected)
        return
    end
    index = positions(selected);
    needed = 4;
    if selected == 1
        needed = double(args{1})^2;
    end
    value = args{index};
    if ~isfloat(value) || issparse(value) || numel(value) < needed
        return
    end
    shape = size(value);
    value = permute(value, [2, 1, 3:ndims(value)]);
    args{index} = [value(:); complex(cast(0, 'like', value), cast(1, 'like', value))];
end
