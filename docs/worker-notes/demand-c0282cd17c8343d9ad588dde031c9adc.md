Inspect trajectory, steady and adaptive mutation sites and existing tests.
Add exact-value and boundary tests within the assigned file set.
Check representative mutants and run the project gate.
Keep production code and fixtures unchanged.
CodeGraph reports an empty index; inspected target source directly. Initial mutation run is active after creating its output parent.
Added private pivot, row-operation, trial-step and waiting-time tests; added public scratch, equality, steady threshold and adaptive scaling tests.
Focused tests pass: 23 library tests and 7 regression-file tests, each suite under 0.02 seconds. Full mutation builds are unusually slow; evaluating focused mutation runs.
Clippy passes. Stopped the full baseline mutation sweep because builds took up to 93 seconds each; running the 39 requested sites against focused regression tests with two build tasks. Added subnormal-time attempt-limit coverage.
