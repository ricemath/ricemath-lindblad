I will inventory the public API and existing validation before changing implementation.
I will capture baseline plain-call pins, then add edge and fixed-seed law tests.
I will pin libm exactly and fix demonstrated invalid-input faults within the task scope.
I will run focused checks; the full gate is reserved for merge tests by this session.
- 2026-12-31T11:11:40Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-96db402dca4b4df6ab8f3a5d5f894cd0.md.
Inventoried 41 numerical functions and public methods; wrote the baseline pin test before implementation changes. The mw-test wrapper invokes cargo with pytest collection flags; trying explicit command mode.
Captured 126 baseline calls in f64/f32; the new exact-version test fails on the original libm constraint as expected. mw-test cannot collect Rust tests (passes --collect-only to cargo), so focused cargo tests are used. Edge coverage is now written and compiling.
The first edge run reproduced Model::jump overflow, qubit_relaxation NaN, and lindblad_rhs NaN. Added finite-result checks and guarded the channel index; captured pins remain the comparison baseline. Added fixed-seed module laws and clean-tree API inventory checks.
Extended edges found steady_state overflow too. Added equivalent NaN checks in the independent Go port; its Jump method already checks bounds. Plain pins stay separate from oracle fixtures so the original fixture manifest is unchanged. ARM64 gate now includes the pin test.
Added per-precision extrema (f32 must test its own largest finite and smallest subnormal values). Extended complex slice probes to simultaneous large real/imaginary components. Driven-qubit denominator underflow and RK4 overflow are now explicit error checks in Rust and Go.
The expanded f32 adaptive edge cases exposed excessive retries when the step cannot advance time; added an equivalent early NoValue check and accepted-state NaN detection. Simultaneous complex extrema also require observation-product NaN checks. Checking pin preservation and law tolerances separately while edge fixes converge.
All 124 baseline pins and all five 2000-case law groups pass; API-name and report/gap coverage pass. Added Go regressions for the shared overflow cases and am running impacted tests plus lint checks. Oracle fixtures remain unchanged.
