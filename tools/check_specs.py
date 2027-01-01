"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs, has the keys below, a `read:` value
for each citation, the routes O, X and P with a test file, and a fixture `<file> all` or
`<file> <key>`; each function of the spec has rows in that file. Each `pub fn` of a function
module is in the `functions` list of exactly one spec of that module, and each function of the
fixture file is in a spec. A spec has status `implemented` exactly when all its functions
exist (a part is an error), and then its test file exists.
"""

import pathlib
import re
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = ["generator", "operators", "observe", "expm", "rk4", "adaptive", "steady", "qubit",
           "jumps", "propagate", "trajectory"]
KEYS = ["name", "module", "status", "row", "functions", "signatures", "summary", "fixture",
        "formula", "range_note", "citations", "validation", "types"]
READ = {"direct", "via", "none"}


def keys_of(fixture_file: str) -> set[str] | None:
    """Return the function names of a fixture file, or None when it is missing."""
    path = ROOT / "tests" / "fixtures" / fixture_file
    if not path.is_file():
        return None
    return {line.split("\t", 1)[0] for line in path.read_text(encoding="utf-8").splitlines()
            if not line.startswith("#")}


def module_functions(errors: list[str]) -> dict[str, str]:
    """Return each `pub fn` of the function modules with its module."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE):
            fns[name] = mod
    return fns


def check_fixture(where: str, fixture: str, listed: list[str], errors: list[str]) -> set[str]:
    """Check the fixture key of a spec; return the functions of its fixture file."""
    parts = fixture.split()
    if len(parts) != 2:
        errors.append(f"{where}: fixture must be '<file> <key>'")
        return set()
    ks = keys_of(parts[0])
    if ks is None:
        errors.append(f"{where}: fixture file {parts[0]} missing")
        return set()
    if parts[1] != "all" and parts[1] not in ks:
        errors.append(f"{where}: fixture key {parts[1]} has no rows in {parts[0]}")
    errors.extend(f"{where}: {f} has no rows in {parts[0]}" for f in listed if f not in ks)
    return ks


def check_text(where: str, text: str, errors: list[str]) -> None:
    """Check the citations and the routes of a spec text."""
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    via_reads = re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)
    if len(via_reads) != len(re.findall(r"^\s+via:", text, re.MULTILINE)):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "X"] or len(tests) != len(routes):
        errors.append(f"{where}: needs the routes O, X and P, each with a test")


def check_status(where: str, top: dict[str, str], listed: list[str], fns: dict[str, str],
                 errors: list[str]) -> None:
    """Check that the status matches the functions that exist."""
    mod, status = top["module"], top["status"]
    exist = [fns.get(f) == mod for f in listed]
    if status not in {"planned", "implemented"}:
        errors.append(f"{where}: status must be planned or implemented")
    elif any(exist) and not all(exist):
        errors.append(f"{where}: only some of {listed} exist in src/{mod}.rs")
    elif all(exist) != (status == "implemented"):
        errors.append(f"{where}: status {status}, but the functions in src/{mod}.rs exist:"
                      f" {all(exist)}")
    elif status == "implemented":
        tests = set(re.findall(r"^\s+test:\s*(\S+)", top["_text"], re.MULTILINE))
        errors.extend(f"{where}: test file {t} missing" for t in sorted(tests)
                      if not (ROOT / t).is_file())


def check_spec(spec: pathlib.Path, fns: dict[str, str], owner: dict[str, str],
               errors: list[str]) -> set[str]:
    """Check one spec file; record its functions in owner; return its fixture functions."""
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    top["_text"] = text
    where = str(spec.relative_to(ROOT))
    missing = [k for k in KEYS if k not in top]
    if missing:
        errors.append(f"{where}: missing keys {missing}")
        return set()
    if spec.stem != top["name"]:
        errors.append(f"{where}: file name differs from name {top['name']}")
    if top["module"] not in MODULES:
        errors.append(f"{where}: module {top['module']} is not a function module")
    listed = [f.strip() for f in top["functions"].strip("[]").split(",") if f.strip()]
    if not listed:
        errors.append(f"{where}: functions list is empty")
    for f in listed:
        if f in owner:
            errors.append(f"{where}: {f} is also in {owner[f]}")
        owner[f] = where
        if f"pub fn {f}<" not in text:
            errors.append(f"{where}: signatures do not name pub fn {f}")
    check_text(where, text, errors)
    check_status(where, top, listed, fns, errors)
    return check_fixture(where, top["fixture"], listed, errors)


def check_batch_spec(errors: list[str]) -> None:
    """Check batch adapters and control helpers against their TOML contracts."""
    path = ROOT / "spec" / "batch.toml"
    if not path.is_file():
        errors.append("spec/batch.toml: missing batch contracts")
        return
    try:
        spec = tomllib.loads(path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as exc:
        errors.append(f"spec/batch.toml: {exc}")
        return
    sources = "\n".join((ROOT / name).read_text(encoding="utf-8")
                        for name in ("src/batch.rs", "src/batch/kernel.rs"))
    public = set(re.findall(r"^pub fn (\w+)", sources, re.MULTILINE))
    entries = spec.get("functions", [])
    names = [entry.get("name") for entry in entries]
    if set(names) != public or len(names) != len(public):
        errors.append("spec/batch.toml: contracts must name every public batch function once")
    if (spec.get("name"), spec.get("module"), spec.get("status")) != (
            "batch", "batch", "implemented"):
        errors.append("spec/batch.toml: expected implemented batch module")
    if spec.get("types") != ["f32", "f64"] or not spec.get("provenance"):
        errors.append("spec/batch.toml: missing types or provenance")
    if set(spec.get("errors", {})) != {"length", "lane", "rounding"}:
        errors.append("spec/batch.toml: missing length, lane or rounding contract")
    check_batch_entries(entries, errors)
    check_batch_routes(spec.get("validation", {}), errors)


def check_batch_entries(entries: list[dict[str, str]], errors: list[str]) -> None:
    """Require a signature and mathematical contract for each batch entry."""
    for entry in entries:
        name = entry.get("name", "")
        if not entry.get("signature", "").startswith(f"pub fn {name}(") and not entry.get(
                "signature", "").startswith(f"pub fn {name}<"):
            errors.append(f"spec/batch.toml: missing signature for {name}")
        errors.extend(f"spec/batch.toml: {name} has no {key}"
                      for key in ("formula", "range") if not entry.get(key))


def check_batch_routes(validation: dict, errors: list[str]) -> None:
    """Require all three routes and test functions that exist."""
    if set(validation) != {"O", "X", "P"}:
        errors.append("spec/batch.toml: expected routes O, X and P")
    for route, evidence in validation.items():
        if not evidence.get("source") or not evidence.get("tests"):
            errors.append(f"spec/batch.toml: {route} needs source and tests")
        for test in evidence.get("tests", []):
            filename, separator, name = test.partition("::")
            test_path = ROOT / filename
            if not separator or not test_path.is_file() or f"fn {name}(" not in (
                    test_path.read_text(encoding="utf-8") if test_path.is_file() else ""):
                errors.append(f"spec/batch.toml: no test {test}")


def main() -> int:
    """Run the check; return the exit code."""
    errors: list[str] = []
    check_batch_spec(errors)
    fns = module_functions(errors)
    owner: dict[str, str] = {}
    fixture_functions: set[str] = set()
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        fixture_functions |= check_spec(spec, fns, owner, errors)
    errors += [f"src/{mod}.rs: pub fn {n} is in no spec" for n, mod in fns.items()
               if n not in owner]
    errors += [f"tests/fixtures: function {n} is in no spec"
               for n in sorted(fixture_functions - {"function"}) if n not in owner]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        return 1
    print(f"check_specs: {len(specs)} specs, {len(owner)} functions, {len(fns)} implemented,"
          " all consistent; batch contracts checked")
    return 0


if __name__ == "__main__":
    sys.exit(main())
