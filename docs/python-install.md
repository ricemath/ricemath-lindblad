# Install pyrmathlindblad

## Install from PyPI

Run this command:

```sh
pip install pyrmathlindblad
```

The package needs Python 3.11 or later.
It has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathlindblad
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathlindblad
```

## Check the install

Run this code.
It uses the example of the package README.
The qubit starts in the excited state and decays for one time unit.

```python
import pyrmathlindblad as rm

rho = [0j, 0j, 0j, 1 + 0j]
relaxed = [0j] * 4
rm.qubit_relaxation(1.0, 0.0, 0.0, rho, 1.0, relaxed)
print(f"excited population: {relaxed[3].real:.6f}")
```

It prints this line:

```text
excited population: 0.367879
```

## Build from source

Use this procedure when no wheel matches your platform.
The steps are for Linux.

1. Install the Rust version that `rust-toolchain.toml` names (the `stable` channel).
2. Install `maturin` 1.9 or later and before 2.
3. Build the C library in the root folder of the repository:

   ```sh
   cargo build --offline --locked -j 2 --release -p ricemath-lindblad-capi
   ```

4. Copy the C library into the package:

   ```sh
   mkdir -p python/pyrmathlindblad/_lib
   cp target/release/libricemath_lindblad_capi.so python/pyrmathlindblad/_lib/
   ```

5. Build the wheel with the command of `tools/gate.sh`:

   ```sh
   cd python
   maturin build --release --offline --locked -j 2 --compatibility linux --target-dir ../target/pyo3 -o ../target/wheels
   ```

6. Install the wheel:

   ```sh
   pip install ../target/wheels/pyrmathlindblad-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the commands.
On macOS, copy `libricemath_lindblad_capi.dylib`.
On Windows, copy `ricemath_lindblad_capi.dll`.

## Use your own C library

The package loads a C library through `ctypes`.
It looks in this order:

1. The file that the environment variable `RICEMATH_LINDBLAD_LIB` names.
2. The folder `_lib/` next to `_native.py` (an installed wheel).
3. The folder `target/release/` of the repository.

When `RICEMATH_LINDBLAD_LIB` is set, the package tries only that file.
Set it to the path of a library that you built:

```sh
RICEMATH_LINDBLAD_LIB=target/release/libricemath_lindblad_capi.so python3 -c "import pyrmathlindblad"
```

## Error when no library is found

When no library loads, `import pyrmathlindblad` raises `LibraryNotFoundError`.
This error is a subclass of `OSError`.
The message names the value of `RICEMATH_LINDBLAD_LIB`, the wheel library and the repository library.
It ends with the system message for each file that failed to load.
It has this form:

```text
RICEMATH_LINDBLAD_LIB=(unset); installed library=<path>; repository library=<path>: <path>: <system message>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathlindblad
```
