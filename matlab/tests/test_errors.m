function test_errors()
    % TEST_ERRORS Preserve outputs and return C failures as structured details.
    % Copyright (c) 2026 Kevin J. Rice
    [value, fault] = ricemath.lindblad.destroy(0, zeros(1));
    assert(isempty(value) && fault.status == 257);
    assert(strcmp(fault.kind_name, 'invalid_input') && strcmp(fault.field, 'd'));
    assert(strcmp(fault.message, 'invalid input d: is outside its range'));
    assert(strcmp(fault.reason, 'is outside its range') && ~isfield(fault, 'expected'));
    [value, norm_value, fault] = ricemath.lindblad.normalize_ket(2, zeros(2, 1), zeros(2, 1));
    assert(isempty(value) && isempty(norm_value));
    assert(strcmp(fault.kind_name, 'no_value') && strcmp(fault.message, 'no value: zero ket'));
    assert(~isfield(fault, 'field') && ~isfield(fault, 'index'));
    actions = {@() ricemath.lindblad.destroy(0, zeros(1)), ...
               @() ricemath.lindblad.normalize_ket(2, zeros(2, 1), zeros(2, 1))};
    messages = {'invalid input d: is outside its range', 'no value: zero ket'};
    kinds = {'invalid_input', 'no_value'};
    for index = 1:numel(actions)
        try
            actions{index}();
            error('test:missing_error', 'Expected a C failure');
        catch fault
            assert(strcmp(fault.identifier, ['ricemath:lindblad:', kinds{index}]));
            assert(strcmp(fault.message, messages{index}));
        end
    end
    [value, fault] = ricemath.lindblad.destroy(2, zeros(2));
    assert(isempty(fault) && isequal(size(value), [2, 2]));
    [value, norm_value, fault] = ricemath.lindblad.normalize_ket(2, [3; 4i], zeros(2, 1));
    assert(isempty(fault) && abs(norm_value - 5) < eps && numel(value) == 2);
    [value, fault] = ricemath.lindblad.bloch_state([0, NaN], 0, 0, zeros(2));
    assert(isempty(value) && strcmp(fault.field, 'x'));
    [value, fault] = ricemath.lindblad.bloch_state([0, 0.5], 0, 0, zeros(2));
    assert(isempty(fault) && isequal(size(value), [2, 2, 1, 2]));
end

%!test
%! test_errors();
