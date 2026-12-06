Plan: read AGENTS.md and dod.md, write fresh_points.py, tests/sverif.rs, report and followups.
No change under src/, capi/, etc. Findings get ignored failing tests.
- start: reading AGENTS.md and dod.md.
- wrote tools/sverif/fresh_points.py (8 functions, mpmath route O; scipy missing so no route X); made 36 rows.
- wrote tests/sverif.rs (7 tests pass with cargo at the user cargo path); no finding of grade C, D or F.
- wrote report (grade B: many statements SKIPPED) and 2 follow-up rows.
- tools/gate.sh could not run: the shell refused the call (permission). Not retried. Reported as SKIPPED D7.6.
- last line: done; commit next.
