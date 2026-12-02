package lindblad

import "errors"

// ErrInvalidInput identifies an invalid argument.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies valid inputs with no finite or unique result.
var ErrNoValue = errors.New("no value")

// InvalidInputError names an invalid argument and explains the failure.
type InvalidInputError struct {
	Name, Reason string
}

func (e *InvalidInputError) Error() string {
	return "invalid input " + e.Name + ": " + e.Reason
}

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool {
	return target == ErrInvalidInput
}

// NoValueError explains why valid inputs gave no value.
type NoValueError struct {
	Reason string
}

func (e *NoValueError) Error() string {
	return "no value: " + e.Reason
}

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool {
	return target == ErrNoValue
}
