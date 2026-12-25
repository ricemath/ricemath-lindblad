//! The pyo3 extension module `pyrmathlindblad._native_pyo3`: the exception classes.
//!
//! The classes have the names, bases and fields of `python/pyrmathlindblad/_errors.py`, and a
//! core [`Error`] maps to the class that the ctypes layer raises for the same C status. The
//! public functions are in [`functions`].
#![forbid(unsafe_code)]

mod functions;
mod keep;

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_lindblad::Error;

/// The dotted module name, also the `__module__` of each class.
const MODULE: &str = "pyrmathlindblad._native_pyo3";

/// The status kinds of the C library: `(status, class name, kind name)`.
const KINDS: [(i32, &str, &str); 5] = [
    (1, "InvalidInputError", "invalid_input"),
    (2, "NoValueError", "no_value"),
    (3, "NullPointerError", "null_pointer"),
    (4, "PanicError", "panic"),
    (5, "UnknownError", "unknown_error"),
];

/// The C kind name of a status, as `rm_lindblad_error_kind_name` gives it.
fn kind_name(status: i32) -> &'static str {
    match status & 255 {
        0 => "ok",
        k => KINDS
            .iter()
            .find(|entry| entry.0 == k)
            .map_or("unknown", |entry| entry.2),
    }
}

/// The class name that the ctypes layer raises for a nonzero status.
fn class_name(status: i32) -> &'static str {
    KINDS
        .iter()
        .find(|entry| entry.0 == status & 255)
        .map_or("UnknownError", |entry| entry.1)
}

/// The C status of a core error, as the C library encodes it (`fault_of`): the kind in the
/// low byte, and for an invalid input the argument position plus one above it.
fn status_of(e: &Error, position: Option<usize>) -> (i32, &'static str, &'static str) {
    match *e {
        Error::InvalidInput { name, reason } => {
            let pos = position
                .and_then(|p| i32::try_from(p).ok())
                .and_then(|p| p.checked_add(1))
                .and_then(|p| p.checked_mul(256))
                .unwrap_or(0);
            (1 | pos, name, reason)
        }
        Error::NoValue { reason } => (2, "", reason),
        _ => (5, "", "unknown core error"),
    }
}

/// Build the exception for a status, with the fields that `LindbladError.__init__` sets.
fn make_error(module: &Bound<'_, PyModule>, status: i32, name: &str, reason: &str) -> PyErr {
    build_error(module, status, name, reason).unwrap_or_else(|err| err)
}

/// The fallible part of [`make_error`].
fn build_error(
    module: &Bound<'_, PyModule>,
    status: i32,
    name: &str,
    reason: &str,
) -> PyResult<PyErr> {
    let kind = kind_name(status);
    let message = format!("{kind}: {name}: {reason}");
    let value = module.getattr(class_name(status))?.call1((message,))?;
    value.setattr("status", status)?;
    value.setattr("kind", status & 255)?;
    value.setattr("kind_name", kind)?;
    value.setattr("name", name)?;
    value.setattr("reason", reason)?;
    let high = status >> 8;
    let position = if high == 0 { None } else { Some(high - 1) };
    value.setattr("position", position)?;
    Ok(PyErr::from_value(value))
}

/// The exception for a core error; `position` is the index of the argument `name` names.
fn core_error(module: &Bound<'_, PyModule>, e: &Error, position: Option<usize>) -> PyErr {
    let (status, name, reason) = status_of(e, position);
    make_error(module, status, name, reason)
}

/// Test hook: raise the exception of a C status with the given field and reason.
#[pyfunction]
#[pyo3(name = "_raise_status", pass_module)]
fn raise_status(module: &Bound<'_, PyModule>, status: i32, name: &str, reason: &str) -> PyErr {
    make_error(module, status, name, reason)
}

/// Test hook: raise the exception of a sample core error (0: invalid input, else no value),
/// and return its C status, field and reason inside the exception.
#[pyfunction]
#[pyo3(name = "_raise_core", pass_module, signature = (variant, position=None))]
fn raise_core(module: &Bound<'_, PyModule>, variant: u8, position: Option<usize>) -> PyErr {
    let e = if variant == 0 {
        Error::InvalidInput {
            name: "rho",
            reason: "has an entry that is not finite",
        }
    } else {
        Error::NoValue {
            reason: "the steady state is not unique",
        }
    };
    core_error(module, &e, position)
}

/// Test hook: the class that the module raises for a status.
#[pyfunction]
#[pyo3(name = "_class_for_status", pass_module)]
fn class_for_status<'py>(
    module: &Bound<'py, PyModule>,
    status: i32,
) -> PyResult<Bound<'py, PyAny>> {
    module.getattr(class_name(status))
}

/// Make a class with `type(name, bases, {"__module__": MODULE})`.
fn new_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// The module `pyrmathlindblad._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(feature = "free-threaded", pymodule(name = "_native_pyo3", gil_used = false))]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let base_bases = PyTuple::new(py, [py.get_type::<PyException>()])?;
    let base = new_class(py, "LindbladError", &base_bases)?;
    base.setattr(
        "__doc__",
        "A C failure, including only numeric fields marked present in detail.",
    )?;
    module.add("LindbladError", &base)?;
    for (status, name, _) in KINDS {
        let other = if status == 1 || status == 3 {
            py.get_type::<PyValueError>()
        } else {
            py.get_type::<PyArithmeticError>()
        };
        let bases = PyTuple::new(py, [base.clone(), other.into_any()])?;
        module.add(name, new_class(py, name, &bases)?)?;
    }
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core, module)?)?;
    module.add_function(wrap_pyfunction!(class_for_status, module)?)?;
    functions::add_all(module)?;
    Ok(())
}
