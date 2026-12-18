"""Write r/R/functions.R, r/NAMESPACE, r/man and r/README.md. Use --check to compare.

The plain words come from docs/pages/functions.md, the rest of the page from README.in.md.
"""

import re
import sys
from pathlib import Path

M = "h, jumps, rates"
MODEL = "list(.cv(h), .cv(jumps), .rv(rates)"


def model(extra: str = "") -> str:
    """Return the array list of a call that takes a model."""
    return MODEL + extra + ")"


H = "nrow(h)"
S = "res$real"
KET = "list(.cv(rho), .cv(sigma))"
ONE = "list(.cv(a))"
# name, public arguments, default of d, count, out length, arrays, reals, result
F = [
    ("complex_expm", "a, t", "nrow(a)", "0", "-1", ONE, "t", "mat"),
    ("lindblad_rhs", M + ", rho", H, "0", "-1", model(", .cv(rho)"), "", "mat"),
    ("liouvillian", M, H, "0", "-1", model(), "", "super"),
    ("effective_hamiltonian", M, H, "0", "-1", model(), "", "mat"),
    ("evolve_adaptive", M + ", rho0, t, tol", H, "0", "-1", model(", .cv(rho0)"), "t, tol",
     "list(rho = .mat(res$out, d), steps = res$size)"),
    ("normalize_ket", "psi", "length(psi)", "0", "d", "list(.cv(psi))", "",
     "list(psi = res$out, norm = res$real)"),
    ("jump_probabilities", M + ", psi", H, "0", "length(rates)", model(", .cv(psi)"), "",
     "list(probabilities = res$out, total = res$real)"),
    ("apply_jump", M + ", which, psi", H, ".count(which)", "d", model(", .cv(psi)"), "",
     "res$out"),
    ("expectation", "op, rho", "nrow(op)", "0", "1", "list(.cv(op), .cv(rho))", "", "res$out[1]"),
    ("trace_of", "a", "nrow(a)", "0", "1", ONE, "", "res$out[1]"),
    ("hermiticity_defect", "a", "nrow(a)", "0", "1", ONE, "", S),
    ("purity_of", "rho", "nrow(rho)", "0", "1", "list(.cv(rho))", "", S),
    ("hermitian_eigenvalues", "a", "nrow(a)", "0", "d", ONE, "", "res$out"),
    ("von_neumann_entropy", "rho", "nrow(rho)", "0", "1", "list(.cv(rho))", "", S),
    ("trace_distance", "rho, sigma", "nrow(rho)", "0", "1", KET, "", S),
    ("hermitian_eigensystem", "a", "nrow(a)", "0", "1", ONE, "",
     "list(values = res$values, vectors = .mat(res$vectors, d))"),
    ("state_fidelity", "rho, sigma", "nrow(rho)", "0", "1", KET, "", S),
    ("destroy", "d", None, "0", "-1", "list()", "", "mat"),
    ("create", "d", None, "0", "-1", "list()", "", "mat"),
    ("number_operator", "d", None, "0", "-1", "list()", "", "mat"),
    ("thermal_state", "d, nbar", None, "0", "-1", "list()", "nbar", "mat"),
    ("coherent_ket", "d, alpha", None, "0", "d", "list(as.complex(alpha))", "", "res$out"),
    ("spin_z", "d", None, "0", "-1", "list()", "", "mat"),
    ("spin_raise", "d", None, "0", "-1", "list()", "", "mat"),
    ("spin_lower", "d", None, "0", "-1", "list()", "", "mat"),
    ("spin_x", "d", None, "0", "-1", "list()", "", "mat"),
    ("spin_y", "d", None, "0", "-1", "list()", "", "mat"),
    ("propagator", M + ", t", H, "0", "-1", model(), "t", "super"),
    ("evolve_exact", M + ", rho0, t", H, "0", "-1", model(", .cv(rho0)"), "t", "mat"),
    ("two_time_correlation", M + ", a, b, rho, tau", H, "0", "1",
     model(", .cv(a), .cv(b), .cv(rho)"), "tau", "res$out[1]"),
    ("correlation_series", M + ", a, b, rho, dtau, samples", H, "0", ".count(samples)",
     model(", .cv(a), .cv(b), .cv(rho)"), "dtau", "res$out"),
    ("evolve_rk4", M + ", rho0, t, steps", H, ".count(steps)", "-1", model(", .cv(rho0)"), "t",
     "mat"),
    ("evolve_rk4_driven", M + ", h1, omega, rho0, t, steps", H, ".count(steps)", "-1",
     model(", .cv(h1), .cv(rho0)"), "omega, t", "mat"),
    ("steady_state", M, H, "0", "-1", model(), "", "mat"),
    ("no_jump_evolve", M + ", psi, t", H, "0", "d", model(", .cv(psi)"), "t",
     "list(psi = res$out, survival = res$real)"),
    ("jump_trajectory", M + ", psi0, t, uniforms", H, "0", "d",
     model(", .cv(psi0), .rv(uniforms)"), "t", "list(psi = res$out, jumps = res$size)"),
    ("qubit_relaxation", "gamma1, gamma_phi, omega, rho0, t", None, "0", "4",
     "list(.cv(rho0))", "gamma1, gamma_phi, omega, t", "mat"),
    ("driven_qubit_steady_state", "omega_rabi, detuning, gamma1, gamma_phi", None, "0", "4",
     "list()", "omega_rabi, detuning, gamma1, gamma_phi", "mat"),
    ("qubit_thermal_relaxation", "gamma1, nbar, gamma_phi, omega, rho0, t", None, "0", "4",
     "list(.cv(rho0))", "gamma1, nbar, gamma_phi, omega, t", "mat"),
    ("bloch_vector", "rho", None, "0", "3", "list(.cv(rho))", "", "res$out"),
    ("bloch_state", "x, y, z", None, "0", "4", "list()", "x, y, z", "mat"),
]


M_ = "matrix of d rows and d columns"
# argument: what it is, with its unit
ARGS = {
    "a": "matrix (for complex_expm its unit is 1 over the unit of t)",
    "h": f"energy matrix, Hermitian {M_}, in rad per unit time",
    "jumps": f"list of jump matrices, each a {M_}, no unit; list() for none",
    "rates": "one rate for each jump matrix, 1 per unit time, at least 0",
    "rho": f"state (density matrix), {M_}, no unit",
    "rho0": f"start state, {M_}, no unit",
    "sigma": f"second state, {M_}, no unit",
    "op": f"measured quantity, {M_}, in its own unit",
    "b": f"second operator, {M_}, in its own unit",
    "psi": "state vector of d complex numbers, no unit",
    "psi0": "start state vector of d complex numbers, no unit",
    "t": "time, in the time unit of the rates, at least 0",
    "tau": "time lag, in the time unit of the rates, at least 0",
    "dtau": "time between samples, in the time unit of the rates, at least 0",
    "samples": "number of samples, a whole number, at most 65536",
    "tol": "relative error limit, no unit",
    "steps": "number of time steps, a whole number",
    "which": "number of the jump matrix, counted from 0",
    "h1": f"drive matrix, Hermitian {M_}, in rad per unit time",
    "omega": "angular frequency, rad per unit time",
    "uniforms": "random numbers above 0 and below 1, two for each jump",
    "nbar": "mean number of quanta, no unit, at least 0",
    "alpha": "complex amplitude of the coherent state, no unit",
    "gamma1": "decay rate, 1 per unit time, at least 0",
    "gamma_phi": "dephasing rate, 1 per unit time, at least 0",
    "omega_rabi": "drive strength, rad per unit time",
    "detuning": "drive frequency minus qubit frequency, rad per unit time",
    "x": "first Bloch component, no unit",
    "y": "second Bloch component, no unit",
    "z": "third Bloch component, no unit",
}
# The result of each function that does not give a plain matrix.
RESULTS = {
    "liouvillian": "a matrix of d*d rows and d*d columns, 1 per unit time",
    "propagator": "a matrix of d*d rows and d*d columns, no unit",
    "lindblad_rhs": "a matrix: the change of each entry of the state per unit time",
    "effective_hamiltonian": "a matrix, in rad per unit time",
    "evolve_adaptive": "a list: rho, the state at time t, and steps, the number of steps",
    "normalize_ket": "a list: psi, the vector of length 1, and norm, the old length",
    "jump_probabilities": "a list: probabilities and total, rates in 1 per unit time",
    "apply_jump": "the state vector after the jump",
    "coherent_ket": "a state vector of d complex numbers",
    "expectation": "one complex number, in the unit of op",
    "trace_of": "one complex number",
    "hermiticity_defect": "one number, at least 0",
    "purity_of": "one number, no unit",
    "hermitian_eigenvalues": "d real numbers, smallest first, in the unit of a",
    "hermitian_eigensystem": "a list: values, smallest first, and vectors, one in each column",
    "von_neumann_entropy": "one number, no unit",
    "trace_distance": "one number from 0 to 1",
    "state_fidelity": "one number from 0 to 1",
    "two_time_correlation": "one complex number",
    "correlation_series": "one complex number for each sample",
    "no_jump_evolve": "a list: psi, the state vector, and survival, the chance of no jump",
    "jump_trajectory": "a list: psi, the state vector at time t, and jumps, their number",
    "bloch_vector": "three real numbers x, y, z, no unit",
}
HELPERS = [
    ("lindblad_version", "Gives the version of the C library.", "", "text"),
    ("error_kind", "Gives the kind of an error code.", "code", "a whole number"),
    ("error_kind_name", "Gives the name of the kind of an error code.", "code", "text"),
]


def input_text(name: str, arg: str) -> str:
    """Return what one argument of one function is."""
    if arg == "d":
        top = 256 if name == "complex_expm" else 16
        return f"number of levels, a whole number from 1 to {top}"
    if arg == "single":
        return "TRUE computes in single precision; FALSE is the default"
    if arg == "code":
        return "the code of an error"
    return ARGS[arg]


def help_page(name: str, title: str, use: str, args: list[str], result: str) -> str:
    """Return one help page."""
    body = [f"\\name{{{name}}}", f"\\alias{{{name}}}", f"\\title{{{name}}}",
            f"\\description{{{title.replace('`', '')}}}", f"\\usage{{\n{use}\n}}"]
    if args:
        items = [f"\\item{{{a}}}{{{input_text(name, a)}}}" for a in args]
        body.append("\\arguments{\n" + "\n".join(items) + "\n}")
    body.append(f"\\value{{{result}}}")
    return "\n".join(body) + "\n"


def documents(root: Path) -> dict[str, str]:
    """Return the help pages and the README."""
    text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    pattern = r"^### (\w+)\n\n\*\*In plain words:\*\*[ ]*(.*?)\n\n"
    words = dict(re.findall(pattern, text, re.MULTILINE | re.DOTALL))
    files: dict[str, str] = {}
    blocks = []
    for name, args, dd, *_ in F:
        names = args.split(", ")
        use = f"{name}({args}" + (f", d = {dd}" if dd else "") + ", single = FALSE)"
        every = names + (["d"] if dd else []) + ["single"]
        result = RESULTS.get(name, "a matrix")
        files[f"r/man/{name}.Rd"] = help_page(name, words[name], use, every, result)
        listed = "\n".join(f"- `{a}`: {input_text(name, a)}" for a in every if a != "single")
        blocks.append(
            f"### {name}\n\n**In plain words:** {words[name]}\n\n"
            f"`{use}`\n\n**Inputs:**\n{listed}\n\n**Result:** {result}.\n"
        )
    for name, title, arg, result in HELPERS:
        args = [arg] if arg else []
        use = f"{name}({arg})"
        files[f"r/man/{name}.Rd"] = help_page(name, title, use, args, result)
        blocks.append(f"### {name}\n\n{title}\n\n`{use}`\n\n**Result:** {result}.\n")
    page = (root / "r/tools/README.in.md").read_text(encoding="utf-8")
    files["r/README.md"] = page.replace("@FUNCTIONS@\n", "\n".join(blocks))
    return files


def outputs() -> dict[str, str]:
    """Return the text of each written file."""
    code = ["# Written by python3 -I tools/r/gen_r.py. Do not edit by hand.", ""]
    for name, args, dd, count, out_len, arrays, reals, result in F:
        signature = args + (f", d = {dd}" if dd else "") + ", single = FALSE"
        has_d = dd is not None or args.split(", ")[0] == "d"
        dim = "d" if has_d else "2"
        value = result
        if result == "mat":
            value = f".mat(res$out, {dim})"
        elif result == "super":
            value = ".mat(res$out, d * d)"
        code.append(
            f"{name} <- function({signature}) {{\n"
            f'  res <- .run("{name}", single, {dim}, {count}, {out_len},\n'
            f"              {arrays}, c({reals}))\n"
            f"  {value}\n}}\n"
        )
    names = [f[0] for f in F] + ["lindblad_version", "error_kind", "error_kind_name"]
    space = ['useDynLib(ricemathlindblad, .registration = TRUE, .fixes = "C_")']
    space += [f"export({n})" for n in names]
    files = {"r/R/functions.R": "\n".join(code), "r/NAMESPACE": "\n".join(space) + "\n"}
    return files | documents(Path(__file__).resolve().parents[2])


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[2]
    for rel, text in outputs().items():
        if "--check" in sys.argv:
            if (root / rel).read_text(encoding="utf-8") != text:
                sys.exit(f"{rel} differs from tools/r/gen_r.py")
        else:
            (root / rel).write_text(text, encoding="utf-8")
