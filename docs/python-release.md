# Releasing the Python package pyrmathlindblad

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a `py-v*` tag is pushed.
Publishing uses PyPI trusted publishing: no token and no secret are stored in the repository.

## Before the first release

Create the trusted publisher on PyPI (project `pyrmathlindblad`) with these fields:

| Field       | Value             |
|-------------|-------------------|
| PyPI project | `pyrmathlindblad` |
| Owner       | `ricemath`        |
| Repository  | `ricemath-lindblad` |
| Workflow    | `wheels.yml`      |
| Environment | `pypi`            |

## Version

The Python version follows the crate version: `version` in `python/pyproject.toml` equals `version` in
the root `Cargo.toml`, and `tools/gate.sh` fails when they differ.
The first PyPI release is 0.1.1 and its tag is `py-v0.1.1`.

## Release steps

1. Bump `version` in `python/pyproject.toml` together with the crate version.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1` for version `0.1.1`.
4. The `publish` job checks that the version equals the tag, then uploads the wheels.

The `publish` job fails if the version in `python/pyproject.toml` does not equal the tag.
A `v*` tag (for example the Rust tag `v0.1.0`) does not start this workflow.
