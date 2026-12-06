Implement the fixed-helper-only MATLAB/Octave gateway from the C header.
Read the repository plan, API contracts and existing gate before writing tests first.
Generate wrappers and a checked dispatch table; add lint and optional Octave gate steps.
Validate generation drift, focused tests and the complete project gate without git writes.
Tests written first; baseline fails because the namespace wrappers do not exist. All optional MATLAB lint/build tools are installed here.
Implemented the three fixed helpers, typed generated dispatch tables, wrappers and configs; checking strict linters before gate integration.
Added only the new MATLAB gate steps and the required AGENTS item. Installed mh_style/mh_lint do not support --ci; the gate uses their --brief equivalent while mh_metric uses --ci.
Removed the redundant MEX entry declaration reported by clang-tidy; rerunning focused gate steps including the real Octave build and tests.
GCC and clang-tidy pass the gateway; cppcheck explores Octave C++ internals and fails there. Testing explicit C preprocessing while the real static-library/MEX build runs.
The real MEX build and Octave infrastructure test pass. Identified cppcheck -isystem as an input-directory interpretation; use its supported include option instead of scanning all installed Octave sources.
Full gate stops at the existing prerequisite regression: it asserts the exact old list of SKIPPED lines and rejects all new required MATLAB skips. The task forbids edits to that test; checking the conflict before proceeding.
Focused generation drift checks reject changed and empty stale files. Ruff, bash syntax, MATLAB lint, GCC, clang-tidy and cppcheck pass. Simulated missing MATLAB tools produce the required SKIPPED lines.
Owner decision recorded in NEEDS_OWNER.json: authorize the protected prerequisite regression update or request a replacement packet. Existing gate steps and protected test are unchanged.
Final focused MATLAB steps passed: generation 0 s, miss_hit 9 s, C lint 2 s, build/fixture-results/Octave 65 s. Full gate remains blocked only by the protected SKIPPED-line regression; no bypass was made.
