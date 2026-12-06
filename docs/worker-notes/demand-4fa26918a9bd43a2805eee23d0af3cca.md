Fix the reported FURB109 finding in the MATLAB generator without changing generated output.
Read PLAN.md, AGENTS.md and the generator; the existing checkout contains the part-1 implementation.
Use a tuple for the fixed table iteration, then check generation and run the project gate.
Changed the outer fixed-table iteration from a list to a tuple; refurb, ruff and generator --check all pass.
The full gate stopped at prerequisite regression test 23: its SKIPPED allowlist omits the required MATLAB optional-tool steps; 33 of 34 prerequisite tests passed. That test is outside this task's authorized paths.
Finished the reported lint fix; generated output is unchanged. GATE GREEN remains blocked by the existing prerequisite-test mismatch.
