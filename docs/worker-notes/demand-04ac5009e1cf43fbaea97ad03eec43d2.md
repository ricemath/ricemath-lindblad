Implement the shared language lint entry point and preserve the existing checks.
Inspect repository rules and current gate parts before making changes.
Add focused isolated script tests, including packaged-crate guards.
Run focused checks and the language lint script; leave the whole gate to merge tests.
Focused selector tests fail as expected without tools/lint.sh; implementing the script with existing strict lint options and untracked-file discovery.
Six isolated Node regressions now pass, including clean/shared history, untracked selection, findings, missing tools and all-language continuation. Moved independent checks; the full language lint run is underway.
First full lint run exposed a sandbox cache restriction and a COBOL format mismatch: these sources use free format. Corrected format and switched Perl discovery to tracked/untracked git paths to avoid altered find output.
All 75 focused selector/prerequisite tests pass. Corrected XLL header discovery to use the compiler installation rather than a filesystem scan; next add moved-command invocation/failure tests.
Added explicit tests of moved MATLAB and Excel checks, including each linter failure stopping later commands. Package tests are Node-based, so no new Rust test requires external tools in the crate archive.
Go and COBOL now pass with a writable cache and free-format syntax. Initial XLL failure came from GCC intrinsic headers passed to clang; corrected discovery to the MinGW platform headers. Rechecking all checks after this correction.
Fourteen lint tests pass, including every moved MATLAB/Excel tool failure. Added a nested clean-environment run because the mw-test launcher itself cannot start with an empty HOME; all assertions still run through mw-test.
Corrected XLL checks pass. The focused mw-test Rust adapter rejected --collect-only; using the same two named cargo integration tests directly as the focused fallback. Added a runtime package guard test and an empty-HOME/system-PATH test.
Focused Rust gate-scope (1 test) and lint-standard (4 tests) pass; parts check and lint-standard checker pass with no added exceptions. Last all-language run has passed through Excel; checking XLL and remaining packages and timing next.
All 16 script tests pass through mw-test (5 seconds), including empty HOME/system PATH and a package copy without tools/. The final lint run has passed XLL; checking remaining languages and the total elapsed time.
All 16 language checks passed in the serial --all run: exit 0, real 163.65 seconds. This meets the three-minute requirement. Full gate remains reserved for merge tests as instructed.
The final script limits execution to two independent languages at a time, with separate scratch directories, for headroom below the time limit. All 85 focused Node tests pass, including the new package and environment guards.
The two-worker --all run passed in 91.53 seconds. Final review found two remaining independent checks (C99/C++ headers and MATLAB MEX source analysis); moved these into the same script and extended failure tests before the last validation.
Final moved-command and prerequisite tests pass: 81 Node tests in 5.31 seconds. MATLAB MEX analysis and both C header syntax checks now pass from tools/lint.sh, with all original flags retained.
Parts, shell syntax, diff whitespace, lint-standard checks, and the final focused gate-scope test pass. The final all-language run has passed through Perl and Excel; awaiting the remaining XLL and language workers.
Finished: final tools/lint.sh --all exits 0 with all 16 languages done in 98.45 seconds. All 81 focused Node tests, focused Rust tooling tests, syntax, parts, lint-standard and diff checks pass. Full tools/gate.sh is intentionally left to merge tests; no publication, source/fixture edits or repository git writes were made by this task.
