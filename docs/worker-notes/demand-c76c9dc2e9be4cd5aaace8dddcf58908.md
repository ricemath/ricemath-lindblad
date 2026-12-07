Plan: trace C, Go and Python replay coverage of the 41 functions; add a report table, a grade C finding for the C gaps, and a guard test in tests/sverif.rs. capi/tests/replay.rs is out of scope, so no C replay is added.
Done: table appended to docs/sverif/report.md, test added. Next: cargo test --test sverif, then the gate.
