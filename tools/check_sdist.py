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


def check_wrapper(script: Path) -> None:
    with tempfile.TemporaryDirectory(prefix="check-sdist-") as temporary:
        root = Path(temporary)
        tools = root / "tools" / "python"
        python = root / "python"
        tools.mkdir(parents=True)
        python.mkdir()
        local_script = tools / "build_sdist.sh"
        shutil.copy2(script, local_script)
        for name in LICENSES:
            (python / name).write_text("python copy\n", encoding="utf-8")
            (root / name).write_text("root licence\n", encoding="utf-8")
        fake = root / "fake-maturin"
        fake.write_text(
            "#!/usr/bin/env python3\n"
            "import pathlib, tarfile, sys\n"
            "assert sys.argv[1] == 'sdist'\n"
            "out = pathlib.Path(sys.argv[sys.argv.index('--out') + 1])\n"
            "out.mkdir(parents=True, exist_ok=True)\n"
            "with tarfile.open(out / 'sample.tar.gz', 'w:gz') as archive:\n"
            "  for name in ('LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'):\n"
            "    archive.add(pathlib.Path('..') / name, arcname='sample/' + name)\n",
            encoding="utf-8",
        )
        fake.chmod(0o755)
        output = root / "dist"
        environment = dict(os.environ, MATURIN=str(fake))
        result = subprocess.run(
            ["bash", str(local_script), str(output)],
            cwd=root,
            env=environment,
            check=False,
            capture_output=True,
            text=True,
            timeout=30,
        )
        if result.returncode:
            raise RuntimeError("sdist wrapper failed: " + result.stderr)
        with tarfile.open(output / "sample.tar.gz", "r:gz") as archive:
            names = archive.getnames()
        for name in LICENSES:
            if names.count("sample/" + name) != 1:
                raise RuntimeError("archive does not contain exactly one " + name)
            if not (python / name).is_file():
                raise RuntimeError("wrapper did not restore " + name)


def check_workflows(repository: Path) -> None:
    workflows = sorted((repository / ".github" / "workflows").glob("*.yml"))
    for workflow in workflows:
        text = workflow.read_text(encoding="utf-8")
        if "maturin sdist" in text:
            raise RuntimeError(str(workflow) + " runs maturin sdist directly")
    wheels = (repository / ".github" / "workflows" / "wheels.yml").read_text(
        encoding="utf-8"
    )
    if "bash tools/python/build_sdist.sh sdist-out" not in wheels:
        raise RuntimeError("wheels.yml does not call the sdist wrapper")


def main() -> int:
    repository = Path(__file__).resolve().parent.parent
    check_wrapper(repository / "tools" / "python" / "build_sdist.sh")
    check_workflows(repository)
    print("source package wrapper and workflow checks passed")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, tarfile.TarError) as error:
        print("sdist check: " + str(error), file=sys.stderr)
        raise SystemExit(1) from error
