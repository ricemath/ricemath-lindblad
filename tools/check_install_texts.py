"""Compatibility entry point for the combined install text checker."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_install_versions import main

raise SystemExit(main(sys.argv[1:]))
