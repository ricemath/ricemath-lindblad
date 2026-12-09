# pyrmathlindblad wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each platform below.
It uses `PyO3/maturin-action`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux_*_x86_64` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux_*_aarch64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_*_arm64` |
| Windows | x64 | `windows-2022` | `win_amd64` |

The workflow sets `manylinux: auto` for the Linux wheels.
It builds the C library inside the manylinux container.
So the glibc version of the library matches the wheel tag.
The workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0` for the macOS wheels.
So the macOS wheels need macOS 11.0 or later.
The workflow sets no minimum Windows version.
A musllinux wheel is not built.
A wheel with `py3-none` tags is not built.

## What is inside a wheel

- The compiled pyo3 module `pyrmathlindblad/_native_pyo3` (the file `_native_pyo3.abi3.so` on Linux).
- The C library of `capi/` in `pyrmathlindblad/_lib/`.
- The ctypes layer: `_native.py`, `_functions.py` and `_errors.py`.
- `__init__.py` and the stub file `__init__.pyi`.
- The marker file `py.typed`.
- The files `LICENSE-MIT` and `LICENSE-APACHE` in the `.dist-info` folder.
- A software bill of materials in the `.dist-info` folder.

`import pyrmathlindblad` uses the compiled module.
It uses the ctypes layer when the compiled module cannot be imported.
`pyrmathlindblad.BACKEND` is `"pyo3"` or `"ctypes"`.

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.9 or later and before 2.

## Source distribution

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How the workflow runs

The workflow starts on a tag that begins with `v` and on a manual start.
Each job builds the C library and the wheel.
It installs the wheel in a new virtual environment.
It runs `python/tests/test_replay.py` against the installed wheel.
The workflow keeps the wheels as workflow artifacts.
It has no publish step.
It uses no token and no secret.
The repository has no `docs/python-release.md` file.
