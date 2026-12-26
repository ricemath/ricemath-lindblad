Plan: add edge-case table test + buffer tests + read:none spec test to tests/sverif.rs (or new tests/sverif_edge.rs), report line, CHANGELOG line.
Why: findings F17, F5 of docs/sverif/report.md.
- 00:01 read AGENTS.md; looking at tests/sverif.rs structure next.
- 2026-12-26T09:55:42Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-6b6f86fb8e3249c0bce3dcb4bd7b59eb.md.
- Decision: append D3.1/3.2/3.5/3.6 table tests + F5 spec test to tests/sverif.rs (helpers reused); then report+CHANGELOG. D3.18 reason and D7.3 may be PARTIAL.
- table+buffer tests pass (34s). Next: F5 spec test, D3.18/20/22/23, D7.3/7.4, report, CHANGELOG
- all new tests pass + clippy clean; remaining: report.md lines, CHANGELOG, full sverif run, lint check. D7.3/D7.4 -> PARTIAL
- final: report+CHANGELOG written, sverif 62 pass, clippy clean. D7.3/D7.4 left open (PARTIAL).
