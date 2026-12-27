I will inspect the Python package API and current gate structure.
I will add pyright verifytypes as a required Python gate step, then fix reported annotations.
I will preserve runtime behavior and public names, and run focused Python typing and lint checks.
Focused pyright reports 95/95 public names typed and 100% completeness.
Removed existing noqa suppressions from three package modules; lint checker, Ruff, formatting, and diff checks pass.
Focused Python pytest was attempted but fixture output and release native library are absent; full gate was not run per session limit.
