# Notes LINDBLAD-INSTALL-TEXTS
- Plan: fix install texts (CPAN/NuGet/Maven/npm) to command-first form; add gate check rejecting absent-from-registry sentences; add tests.
- Start: reading AGENTS.md, gate.sh, install text lines.
- Found: install texts already command-first except kotlin/README (gradle then fallback, ok); kotlin/gate.sh:43 block count check failing; check_install_versions self-test lacks Maven/CPAN cases.
