#!/usr/bin/env python3
"""Check the sdist wrapper and workflow without building the project."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

LICENSES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


class CheckError(RuntimeError):
    """Report a failed source package check."""


def run(command: list[str], *, cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    """Run a bounded subprocess for the sdist wrapper check."""
    return subprocess.run(  # noqa: S603 -- command is a fixed local test script
        command,
        cwd=cwd,
        env=env,
        check=False,
        capture_output=True,
        text=True,
        timeout=30,
    )


def require(*, condition: bool, message: str) -> None:
    """Stop the check when a requirement is false."""
    if not condition:
        raise CheckError(message)


def check_wrapper(script: Path) -> None:
    """Check licence restoration after successful and failed wrapper runs."""
    with tempfile.TemporaryDirectory(prefix="check-sdist-") as temporary:
        root = Path(temporary)
        tools = root / "tools" / "python"
        python = root / "python"
        tools.mkdir(parents=True)
        python.mkdir()
        local_script = tools / "build_sdist.sh"
        shutil.copy2(script, local_script)
        originals = {}
        for name in LICENSES:
            (python / name).write_text("python copy " + name + "\n", encoding="utf-8")
            originals[name] = (python / name).read_bytes()
            (root / name).write_text("root licence\n", encoding="utf-8")
        fake = root / "fake-maturin"
        fake.write_text(
            "#!/usr/bin/env python3\n"
            "import os, pathlib, tarfile, sys\n"
            "assert sys.argv[1] == 'sdist'\n"
            "assert not any(pathlib.Path(name).exists() for name in "
            "('LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'))\n"
            "if os.environ.get('FAKE_MATURIN_FAIL'):\n"
            "  raise SystemExit(9)\n"
            "out = pathlib.Path(sys.argv[sys.argv.index('--out') + 1])\n"
            "out.mkdir(parents=True, exist_ok=True)\n"
            "with tarfile.open(out / 'sample.tar.gz', 'w:gz') as archive:\n"
            "  for name in ('LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'):\n"
            "    archive.add(pathlib.Path('..') / name, arcname='sample/' + name)\n",
            encoding="utf-8",
        )
        fake.chmod(0o755)
        output = root / "dist"
        environment = os.environ | {"MATURIN": str(fake)}
        result = run(["bash", str(local_script), str(output)], cwd=root, env=environment)
        if result.returncode:
            message = f"sdist wrapper failed: {result.stderr}"
            raise CheckError(message)
        with tarfile.open(output / "sample.tar.gz", "r:gz") as archive:
            names = archive.getnames()
        for name in LICENSES:
            require(
                condition=names.count("sample/" + name) == 1,
                message="archive lacks one " + name,
            )
            if (python / name).read_bytes() != originals[name]:
                message = "wrapper did not restore " + name
                raise CheckError(message)
        failure_environment = environment | {"FAKE_MATURIN_FAIL": "1"}
        failed = run(["bash", str(local_script), str(output)], cwd=root, env=failure_environment)
        if failed.returncode == 0:
            message = "sdist wrapper hid maturin failure"
            raise CheckError(message)
        for name in LICENSES:
            if (python / name).read_bytes() != originals[name]:
                message = f"wrapper did not restore {name} after failure"
                raise CheckError(message)


def check_workflows(repository: Path) -> None:
    """Reject direct maturin sdist calls and require wrapper use."""
    workflows = sorted((repository / ".github" / "workflows").glob("*.yml"))
    for workflow in workflows:
        text = workflow.read_text(encoding="utf-8")
        if "maturin sdist" in text:
            message = str(workflow) + " runs maturin sdist directly"
            raise CheckError(message)
    wheels = (repository / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    if "bash tools/python/build_sdist.sh sdist-out" not in wheels:
        message = "wheels.yml does not call the sdist wrapper"
        raise CheckError(message)


def main() -> int:
    """Run source package wrapper and workflow checks."""
    repository = Path(__file__).resolve().parent.parent
    check_wrapper(repository / "tools" / "python" / "build_sdist.sh")
    check_workflows(repository)
    print("source package wrapper and workflow checks passed")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, CheckError, tarfile.TarError) as error:
        print("sdist check: " + str(error), file=sys.stderr)
        raise SystemExit(1) from error
