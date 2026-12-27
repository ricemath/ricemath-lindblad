I will read PLAN.md and the applicable repository rules, then inspect the named install pages and existing standard-library checks.
I will remove only obsolete registry release numbers from install prose and add a focused gate check for pip/npm install lines.
I will run the check and relevant gate steps without running the full gate, which exceeds this session's budget.
- 2026-12-27T02:51:03Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: README.md, docs/excel.md, docs/matlab.md, docs/python-release.md, docs/worker-notes/demand-7c3fd7df9ad34e5ba17973cba57203c0.md, go/README.md, python/README.md, tools/check_install_versions.py, tools/gate.sh, wasm/js/README.md.
The install check and page self-tests pass. I verified the freshly packaged crate includes both fixtures and its unpacked cargo test now passes; next I am reviewing the final diff and recording the full-gate limitation.
