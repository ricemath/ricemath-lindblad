import json, re, subprocess, sys, os
sys.path.insert(0, "tools")
sys.path.insert(0, ".scratch")
import check_pages as cp
from examples import EXAMPLES, QS1, QS2

B = cp.B
old = subprocess.run(["git", "show", "HEAD:README.md"], capture_output=True, text=True).stdout
if "## Install" not in old:
    old = open(".scratch/old_README.md").read()
else:
    open(".scratch/old_README.md", "w").write(old)
sigs = json.load(open(".scratch/sigs.json"))
ftext = open("docs/pages/functions.md").read()
outputs = json.load(open(".scratch/outputs.json")) if os.path.exists(".scratch/outputs.json") else {}

# ---- functions.md sections
secs = {}
for m in re.finditer(r"^### (.+?)\n(.*?)(?=^#{1,3} |\Z)", ftext, re.M | re.S):
    secs[m.group(1).strip()] = m.group(2)
order = [m.group(1).strip() for m in re.finditer(r"^### (.+?)$", ftext, re.M)]


def field(body, name):
    m = re.search(r"^\*\*" + re.escape(name) + r"\*\*[ ]*(.*?)(?=\n\n|\Z)", body, re.M | re.S)
    return m.group(1).strip() if m else ""


# ---- old table rows
rows = {}
for line in old.splitlines():
    m = re.match(r"^\| `(\w+)` \| (.*)$", line)
    if m:
        rows[m.group(1)] = line


def split_top(s):
    out, depth, cur = [], 0, ""
    for ch in s:
        if ch in "<([":
            depth += 1
        elif ch in ">)]":
            depth -= 1
        if ch == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur.strip())
    return out


def get_sig(name):
    short = name.split("::")[-1]
    cands = sigs[short]
    if name.startswith("Model::"):
        c = [x for x in cands if x[0].endswith("model.rs")][0]
    else:
        c = [x for x in cands if not x[0].endswith(("model.rs", "complex.rs"))][0]
    s = c[1]
    m = re.match(r"pub fn (\w+)\s*(<[^>]*>)?\s*\((.*)\)\s*(?:->\s*(.*))?$", s)
    return m.group(1), m.group(2) or "", split_top(m.group(3)), (m.group(4) or "").strip()


def bullets(body):
    res = {}
    for m in re.finditer(r"^- ((?:`\w+`(?:, )?)+): (.*)$", body, re.M):
        for n in re.findall(r"`(\w+)`", m.group(1)):
            res[n] = m.group(2)
    return res


UNITS = {
    "h": "rad per unit time", "h1": "rad per unit time", "rates": "1 per unit time", "gamma1": "1 per unit time",
    "gamma_phi": "1 per unit time", "omega": "rad per unit time", "omega_rabi": "rad per unit time",
    "detuning": "rad per unit time", "t": "unit time", "tau": "unit time", "dtau": "unit time",
    "d": "count", "n": "count", "steps": "count", "k": "count", "which": "count",
    "op": "unit of the operator", "a": "unit of the matrix", "b": "unit of the operator",
}


def unit_of(fn, name):
    if fn == "complex_expm" and name == "a":
        return "1 per unit time"
    if fn in ("two_time_correlation", "correlation_series") and name == "a":
        return "unit of the operator"
    if name in ("out", "work", "values", "vectors"):
        return "none (storage)"
    return UNITS.get(name, "none")


def split_text(text):
    parts, depth, bt, cur = [], 0, False, ""
    for ch in text:
        if ch == "`":
            bt = not bt
        if ch == "(":
            depth += 1
        if ch == ")":
            depth -= 1
        if ch == "," and depth == 0 and not bt:
            parts.append(cur.strip())
            cur = ""
        else:
            cur += ch
    parts.append(cur.strip())
    return parts[0], "; ".join(p for p in parts[1:] if p)


WORKFIX = {("lindblad_rhs", "work"): "scratch space of `2*d*d` complex numbers",
           ("complex_expm", "work"): "scratch space of `2*n*n` complex numbers",
           ("propagator", "work"): "scratch space of `3*d^4` complex numbers",
           ("evolve_exact", "work"): "scratch space of `4*d^4` complex numbers",
           ("liouvillian", "work"): "scratch space of `d*d` complex numbers"}

NOVALUE = {
    "normalize_ket": "`psi` is the zero vector, so it has no direction. Give a vector that is not zero.",
    "apply_jump": "The chosen jump matrix turns `psi` into the zero vector, so the result has no direction. Choose another channel or another `psi`.",
    "jump_trajectory": "The start vector is the zero vector, the random numbers run out, or the history has more than 4096 jumps. Give a vector that is not zero, more random numbers, or a shorter time.",
    "steady_state": "A pivot of the elimination is zero or very small, so the steady state is not unique or not stable. Check that the model has one steady state.",
    "complex_expm": "The exponential overflows because the norm of `t A` is too large. Use a smaller `t` or a smaller matrix.",
    "propagator": "The matrix exponential overflows because `S t` is too large. Use a smaller `t` or smaller rates.",
    "evolve_exact": "The matrix exponential overflows because `S t` is too large. Use a smaller `t` or smaller rates.",
    "two_time_correlation": "The matrix exponential overflows because `S tau` is too large. Use a smaller `tau` or smaller rates.",
    "correlation_series": "The matrix exponential overflows because `S dtau` is too large. Use a smaller `dtau` or smaller rates.",
    "evolve_adaptive": "The method reaches its limit of attempts. Use a larger `tol`, a shorter `t` or smaller rates.",
}

TYPES = {
    "Model::new": """**Types used by this function:**

- `Model<'a, T>` holds the energy matrix `h`, the jump matrices, the rates and the size `d`. It has no public fields. Read them with `dim`, `jump_count`, `hamiltonian`, `jump` and `rate`. It is `Clone`, `Copy` and `Debug`.
- `Complex<T>` is a complex number. It has two public fields: `re` (the real part, type `T`) and `im` (the imaginary part, type `T`). `Complex::new(re, im)`, `Complex::real(re)`, `Complex::zero()` and `Complex::one()` make values.
- `Error` is a non-exhaustive enum. Its variants are `InvalidInput { name, reason }` (the argument `name` is not valid, and `reason` says why) and `NoValue { reason }` (no value exists, and `reason` says why). Both fields are `&'static str`. Use a wildcard arm in a `match`.
- `Float` is a sealed trait. `f32` and `f64` implement it. `T` in each call is one of these two types.
- `MAX_DIM` is 16 and `MAX_SUPER` is 256 (the largest sizes).""",
}

MODEL_UNITS = {"Model::new": "none", "Model::dim": "count", "Model::jump_count": "count",
               "Model::hamiltonian": "rad per unit time", "Model::jump": "none", "Model::rate": "1 per unit time"}


def result_unit(name):
    if name in MODEL_UNITS:
        return MODEL_UNITS[name]
    row = rows.get(name, "")
    cells = row.split(" | ")
    if len(cells) > 1:
        ps = re.findall(r"\(([^()]*)\)", cells[1])
        ps = [p.replace("`U^-1`", "unit time").replace("`U`", "1 per unit time").replace("`", "") for p in ps]
        if ps:
            return "; ".join(ps)
    return "none"


def anchor(name):
    return re.sub(r"[^a-z0-9_]", "", name.lower())


def section(name):
    body = secs[name]
    fn, gen, params, ret = get_sig(name)
    ret = ret.replace("Self", "Model<'a, T>")
    sig_lines = []
    if name.startswith("Model::"):
        sig_lines.append("// in impl<'a, T: Float> Model<'a, T>")
    if len(params) > 2 or len(", ".join(params)) > 60:
        sig_lines.append(f"pub fn {fn}{gen}(")
        sig_lines += [f"    {p}," for p in params]
        sig_lines.append(")" + (f" -> {ret}" if ret else ""))
    else:
        sig_lines.append(f"pub fn {fn}{gen}({', '.join(params)})" + (f" -> {ret}" if ret else ""))
    short = name.split("::")[-1]
    bl = bullets(body)
    table = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    for p in params:
        if p in ("&self",):
            continue
        pname, _, ptype = p.partition(":")
        pname, ptype = pname.strip(), ptype.strip()
        text = bl.get(pname)
        if (short, pname) in WORKFIX:
            text = WORKFIX[(short, pname)]
        if text is None:
            print("MISSING input text", name, pname, file=sys.stderr)
            text = "see the call"
        meaning, limits = split_text(text)
        if not limits:
            if pname in ("out", "work", "vectors", "values"):
                limits = "at least that many entries; longer is allowed"
            elif pname == "model":
                limits = "made by `Model::new`"
            else:
                limits = "none"
        table.append(f"| `{pname}` | `{ptype}` | {unit_of(short, pname)} | {meaning} | {limits} |")
    if len(table) == 2:
        table = ["This function has no inputs except the model that it is called on."]
    plain = field(body, "In plain words:")
    res = field(body, "Result:")
    fails = field(body, "It fails when:")
    meth = field(body, "Method:")
    ruText = result_unit(name)
    rtype = ret if ret else "()"
    resline = f"Type: `{rtype}`. Unit: {ruText}. {res}"
    if "never fails" in fails.lower():
        err = "This function never fails."
    else:
        err = (f"- `Error::InvalidInput {{ name, reason }}`: {fails} Correct the input that `name` shows.")
        if short in NOVALUE:
            err += f"\n- `Error::NoValue {{ reason }}`: {NOVALUE[short]}"
    ex = EXAMPLES[name]
    out = outputs.get(name, "TBD\n")
    parts = [f"### `{name}`", "", f"**In plain words:** {plain}", "",
             "**Call:**", "", "```rust", "\n".join(sig_lines), "```", "",
             "**Inputs:**", "", "\n".join(table), "",
             f"**Result:** {resline}", "",
             "**Errors:**", "", err, ""]
    if name in TYPES:
        parts += [TYPES[name], ""]
    parts += ["**Example:**", "", "```rust", ex.rstrip("\n"), "```", "", "Printed result:", "", "```text", out.rstrip("\n"), "```", "",
              f"**Method:** {meth}", ""]
    return "\n".join(parts)


def absolutize(text):
    def fix(m):
        t = m.group(2)
        if t.startswith(("http", "#")):
            return m.group(0)
        return f"{m.group(1)}({B}{t})"
    return re.sub(r"(\[[^\]]*\])\(([^)]*)\)", fix, text)


# ---- parts of the old README
plain_desc = re.search(r"^## In plain words\n\n(.*?)\n\n", ftext, re.M | re.S).group(1)
words = re.search(r"^## Words to know\n\n(.*?)\n\n## ", ftext, re.M | re.S).group(1)
features = re.search(r"All formulas use `hbar = 1`.\n\n(.*?)\n\n## Install", old, re.S).group(1)
guides = re.search(r"## What you can calculate\n\n(.*?)\n\n## Functions", old, re.S).group(1)
table_head = re.search(r"(\| Function \|.*\n\|---.*)\n", old).group(1)
errors_old = re.search(r"## Errors and inputs\n\n(.*?)\n\n## Number types", old, re.S).group(1)
numtypes = re.search(r"## Number types\n\n(.*?)\n\n## Accuracy", old, re.S).group(1)
fn_intro = re.search(r"## Functions\n\n(.*?)\n\nThe error columns", old, re.S).group(1)
fn_intro = fn_intro.replace("(see [src/lib.rs](src/lib.rs))", f"(see [src/lib.rs]({B}src/lib.rs))")

index = [table_head.replace("| Function |", "| Function (link) |", 1)]
for line in old.splitlines():
    m = re.match(r"^\| `(\w+)` \| (.*)$", line)
    if m:
        index.append(f"| [`{m.group(1)}`](#{m.group(1)}) | {m.group(2)}")

release_notes = """### Unreleased

- Sixteen new functions: `spin_z`, `spin_raise`, `spin_lower`, `spin_x`, `spin_y`, `hermitian_eigenvalues`, `hermitian_eigensystem`, `von_neumann_entropy`, `trace_distance`, `state_fidelity`, `evolve_rk4_driven`, `two_time_correlation`, `correlation_series`, `qubit_thermal_relaxation`, `bloch_vector` and `bloch_state`.
- A page for each function, with plain words, inputs, result, errors, an example and the method.

### 0.1.1 (2026-12-08)

- Crate `ricemath-lindblad` 0.1.1 on crates.io.

### 0.1.0 (2026-12-08)

First release, for `f32` and `f64`, with 25 functions:

- Lindblad equation: `lindblad_rhs`, `liouvillian` and `effective_hamiltonian`.
- Oscillator tools: `destroy`, `create`, `number_operator`, `thermal_state` and `coherent_ket`.
- State checks: `expectation`, `trace_of`, `hermiticity_defect` and `purity_of`.
- Matrix exponential: `complex_expm`.
- Time evolution: `evolve_rk4`, `evolve_adaptive`, `propagator` and `evolve_exact`.
- Steady state: `steady_state`.
- One qubit: `qubit_relaxation` and `driven_qubit_steady_state`.
- Quantum jumps: `normalize_ket`, `jump_probabilities`, `apply_jump`, `no_jump_evolve` and `jump_trajectory`.
- Checked inputs: a `Model` that checks the energy matrix, the jump matrices and the rates.
- Each result agrees with an independent high-precision calculation.
- MIT and Apache 2.0 licences, at your option.

Other packages of this library have their own pages: Python `pyrmathlindblad` 0.1.1 (2026-12-11) and JavaScript `@ricemath/lindblad` 0.1.1 (2026-12-12).

See the full list in [CHANGELOG.md](""" + B + "CHANGELOG.md)."

readme = f"""# ricemath-lindblad

{cp.LANGUAGES}

{plain_desc}

This crate solves the Lindblad master equation for small dense open quantum systems.
It is for engineers and scientists who use Rust.
It uses Liouvillian propagation, Runge-Kutta 4, Dormand-Prince 5(4) and quantum jump trajectories.
All formulas use `hbar = 1`.

{features}

## Install

```sh
cargo add ricemath-lindblad
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-lindblad = "0.1"
```

- Rust version: 1.85 or newer (edition 2024).
- Platforms: any platform that Rust supports. The crate uses no operating-system call and no allocation.
- For `no_std`, add `default-features = false` to the dependency. The default `std` feature is enabled.
- Import line: `use ricemath_lindblad::{{Complex, Model, evolve_exact}};` (import the names that you use).

The same library is also in other languages:

- Python: `pip install pyrmathlindblad` (see [docs/python.md]({B}docs/python.md)).
- JavaScript: `npm install @ricemath/lindblad` (see [docs/wasm.md]({B}docs/wasm.md)).
- Go: not released. `go get` does not work yet. Build from a checkout: `cd go && go build ./...` (see [docs/go.md]({B}docs/go.md)).
- C, Perl, MATLAB and Octave, and Excel: in the repository, in no package registry. Build from a checkout (see [docs/c-api.md]({B}docs/c-api.md), [docs/perl.md]({B}docs/perl.md), [docs/matlab.md]({B}docs/matlab.md), [docs/excel.md]({B}docs/excel.md) and [docs/excel-xll.md]({B}docs/excel-xll.md)).

## Quick start

This program evolves an excited qubit for one time unit at decay rate one.
It prints the chance to find the qubit still excited.

```rust
{QS1.rstrip()}
```

Printed result:

```text
{outputs.get("quick_start_1", "TBD").rstrip()}
```

This program gives a size that is not valid.
The function returns an error, and the program prints its message.

```rust
{QS2.rstrip()}
```

Printed result:

```text
{outputs.get("quick_start_2", "TBD").rstrip()}
```

## Functions

{fn_intro}

Run each example below in a function that returns `Result<(), ricemath_lindblad::Error>`.

Words to know:

{words}

The error columns give the largest error against a high-precision calculation, in units of `eps * scale`, for f64 and f32.
The source is [docs/validation-report.json]({B}docs/validation-report.json). The ranges are short forms of each function spec.

Model: [`Model::new`](#modelnew), [`Model::dim`](#modeldim), [`Model::jump_count`](#modeljump_count), [`Model::hamiltonian`](#modelhamiltonian), [`Model::jump`](#modeljump) and [`Model::rate`](#modelrate).

{chr(10).join(index)}

Guides:

{absolutize(guides)}

The [guide index]({B}docs/guide/index.md) maps questions to pages.

""" + "\n".join(section(n) for n in order) + f"""
## Errors

{absolutize(errors_old).replace("[specification](spec/)", f"[specification]({B}spec/)")}

## Number types

{numtypes}

## Accuracy

The [validation report]({B}docs/validation-report.json) covers all 25 functions of release 0.1.
For each float type, it has 381 rows: 141 expected-error rows and 236 comparison rows against NumPy and SciPy.

What was compared:

- Each function against a high-precision calculation (mpmath at 60 digits). A second calculation checks the first one.
- Each function against NumPy and SciPy in float64.
- Properties, for example that evolution keeps the trace and the Hermitian form.

Each row has a bound: error <= `k * epsilon * scale`.
The report gives `worst_error` in units of `epsilon * scale`.
`k` is the largest bound factor for that function and type.

The largest error:

- Of the exact methods, `evolve_exact` has the largest error: 2775.000 for `f64` and 1599.748 for `f32`.
- `evolve_adaptive` has a larger number for `f64` (1651601581018.551) and for `f32` (3076.383), because its rows include the error of the method at the tolerance that the caller supplies.
- The check of RK4 tests the discrete RK4 method. Thus its bound excludes time-discretization error.
- These results do not give a uniform physical accuracy guarantee.
- The methods and bounds are in the [specifications]({B}spec/).

## Sources

The methods come from the published literature. The code is new: no upstream code is ported.

- Lindblad equation and generator: Lindblad (1976); Gorini, Kossakowski and Sudarshan (1976).
- Master equation, propagation, steady state and qubits: Breuer and Petruccione.
- Oscillator operators and states: Walls and Milburn; Gerry and Knight.
- Expectation values and state checks: Nielsen and Chuang.
- Qubit optical Bloch equations: Allen and Eberly.
- Runge-Kutta 4: Butcher.
- Adaptive Dormand-Prince pair: Dormand and Prince (1980); Hairer, Norsett and Wanner.
- Matrix exponential: Moler and Van Loan (2003); Higham (2005).
- Steady-state elimination: Golub and Van Loan.
- Quantum jump method: Dalibard, Castin and Molmer (1992); Dum, Zoller and Ritsch (1992); Plenio and Knight (1998).
- Test values: mpmath 1.4.1, NumPy 2.5.5 and SciPy 1.18.1 (BSD-3-Clause).

[PROVENANCE.md]({B}PROVENANCE.md) lists each source, its licence and whether its text was read. See also [spec/]({B}spec/) and [NOTICE]({B}NOTICE).

## Release notes

{release_notes}

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-lindblad/issues).

{cp.FOOTER}
"""
open("README.md", "w").write(readme)

# ---- tests
def fnname(n):
    return n.replace("::", "_").lower()


gen = ["// GENERATED EXAMPLES BEGIN",
       "// Each README example has a tested copy below. The test runs the copy, captures what it prints",
       "// and compares it with the block that follows the example in README.md.",
       "use std::cell::RefCell;",
       "",
       "thread_local! {",
       "    static CAPTURED: RefCell<String> = const { RefCell::new(String::new()) };",
       "}",
       "",
       "macro_rules! println {",
       "    ($($arg:tt)*) => {",
       "        CAPTURED.with(|captured| {",
       "            use std::fmt::Write as _;",
       "            let _ = writeln!(captured.borrow_mut(), $($arg)*);",
       "        })",
       "    };",
       "}",
       "",
       "fn tokens(text: &str) -> String {",
       "    text.chars().filter(|c| !c.is_whitespace()).collect()",
       "}",
       "",
       "fn example_blocks(heading: &str) -> Vec<(String, String)> {",
       "    let readme = include_str!(\"../README.md\");",
       "    let rest = readme.split_once(&format!(\"\\n{heading}\\n\")).map_or(\"\", |(_, rest)| rest);",
       "    let body = rest.split(\"\\n## \").next().unwrap_or(\"\");",
       "    let body = body.split(\"\\n### \").next().unwrap_or(\"\");",
       "    body.split(\"```rust\\n\")",
       "        .skip(1)",
       "        .map(|piece| {",
       "            let code = piece.split(\"```\").next().unwrap_or(\"\");",
       "            let shown = piece.split_once(\"```text\\n\").map_or(\"\", |(_, text)| text);",
       "            (code.to_string(), shown.split(\"```\").next().unwrap_or(\"\").to_string())",
       "        })",
       "        .collect()",
       "}",
       "",
       "fn tested_copy(name: &str) -> String {",
       "    let source = include_str!(\"doc_examples.rs\");",
       "    let after = source.split_once(&format!(\"// BEGIN {name}\\n\")).map_or(\"\", |(_, rest)| rest);",
       "    after.split(&format!(\"// END {name}\\n\")).next().unwrap_or(\"\").to_string()",
       "}",
       "",
       "fn check(",
       "    heading: &str,",
       "    index: usize,",
       "    name: &str,",
       "    run: impl FnOnce() -> Result<(), ricemath_lindblad::Error>,",
       ") -> Result<(), ricemath_lindblad::Error> {",
       "    CAPTURED.with(|captured| captured.borrow_mut().clear());",
       "    run()?;",
       "    let actual = CAPTURED.with(|captured| captured.borrow().clone());",
       "    let (code, expected) = example_blocks(heading).get(index).cloned().unwrap_or_default();",
       "    assert!(!code.is_empty(), \"no README example {index} under {heading}\");",
       "    assert!(",
       "        tokens(&code) == tokens(&tested_copy(name)),",
       "        \"README code of {name} differs from its tested copy\"",
       "    );",
       "    assert!(actual == expected, \"@@{name}@@\\n{actual}@@END@@\");",
       "    Ok(())",
       "}",
       ""]
for i, (qs, ret) in enumerate([(QS1, True), (QS2, False)], 1):
    nm = f"quick_start_{i}"
    gen += [f"mod {nm} {{", f"    // BEGIN {nm}"]
    gen += ["    " + l if l else "" for l in qs.rstrip("\n").split("\n")]
    gen += [f"    // END {nm}"]
    gen += ["    pub fn run() -> Result<(), ricemath_lindblad::Error> {"]
    gen += ["        main()" if ret else "        main();\n        Ok(())", "    }", "}", ""]
    gen += ["#[test]", f"fn readme_example_{nm}() -> Result<(), ricemath_lindblad::Error> {{",
            f"    // Given the README program {i} of Quick start, when it runs, then it prints the block after it.",
            f"    check(\"## Quick start\", {i-1}, \"{nm}\", {nm}::run)", "}", ""]
for n in order:
    nm = fnname(n)
    gen += ["#[test]", f"fn readme_example_{nm}() -> Result<(), ricemath_lindblad::Error> {{",
            f"    // Given the README example of {n}, when it runs, then it prints the block after it.",
            f"    check(\"### `{n}`\", 0, \"{nm}\", || -> Result<(), ricemath_lindblad::Error> {{",
            f"        // BEGIN {nm}"]
    gen += ["        " + l if l else "" for l in EXAMPLES[n].rstrip("\n").split("\n")]
    gen += [f"        // END {nm}", "        Ok(())", "    })", "}", ""]
gen.append("// GENERATED EXAMPLES END")
src = open("tests/doc_examples.rs").read()
if "// GENERATED EXAMPLES BEGIN" in src:
    src = src.split("// GENERATED EXAMPLES BEGIN")[0].rstrip("\n") + "\n"
open("tests/doc_examples.rs", "w").write(src + "\n" + "\n".join(gen) + "\n")
print("done", len(order), "functions")
