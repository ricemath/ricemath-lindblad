Implement the part 4 C ABI wrappers and unit tests in capi/src/lib.rs.
Read the repository plan, provenance rules, and existing ABI conventions before changes.
Write failing tests first, verify core bit parity and error/output behavior for both precisions.
Run the focused C library tests and the declared gate; leave all work on disk for the launcher.
Read the ABI helpers and core contracts; wrappers will stage complex outputs and expose trajectory scalar results through separate output pointers, matching existing ABI practice.
Added fixture-driven tests for all fourteen functions in both precisions and confirmed compilation fails on the missing C exports. Implemented wrappers using existing staging helpers; running the focused suite now.
Fixed test compilation issues in the new macro; focused tests and strict workspace lint checks are now running. No lint exceptions or dependencies added.
Strict workspace clippy passed without exceptions. Initial runtime checks found four mistaken expected null-output positions in tests; corrected them to match the expanded C parameter lists.
All initial 87 C tests passed. Added core-module failure checks, including exhausted trajectory uniforms, to verify complete detail replacement and unchanged output/work buffers even after core computation starts.
- 2026-12-03T10:06:53Z launcher: no commit for 60 s; 533 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-a70cd80228244bc3b6fe5babbef82fa2.md.
The added failure tests cover invalid evolution times, insufficient steady-state scratch, and trajectory exhaustion; build jobs are serialized by Cargo while the workspace gate completes.
Expanded focused suite passed: 95 tests in 0.16 seconds. The initial gate had compiled the earlier expected-position assertions; the final gate uses the corrected tests and is progressing through workspace checks.
Workspace tests and docs passed in the final gate; no_std checks are running. Removed trailing whitespace found by diff inspection; formatting and diff checks pass.
Added a largest-dimension propagator check for both precisions on the documented 16 MiB stack, comparing core bits and an untouched output tail; this verifies the otherwise unexercised large-buffer path.
Final gate passed host no_std tests and documentation, then reached the microcontroller build. The maximum-dimension C tests compiled and are running; final verification remains in progress.
Changed the large-buffer test to dimension five, the first dimension above the small-buffer threshold, so it exercises the same large stack buffers while keeping the test comfortably below the time limit.
The gate reached Go lint but staticcheck could not write its default cache on the read-only home filesystem. Rerunning with XDG_CACHE_HOME under /tmp; repository configuration remains unchanged. The replaced dimension-sixteen test exceeded sixty seconds, confirming the need for the smaller boundary case.
Verification is rerunning with writable tool caches. The code and tests are complete, with fourteen paired exports, no new public result structs, no dependencies, and no lint exceptions.
The new large-buffer boundary test exposed a real stack overflow caused by temporary Buf moves. Replaced those temporaries with arrays initialized directly in the staging frame; verifying the fix before the final gate.
The direct-array staging fix passed both large-buffer tests on a 16 MiB stack in 0.07 seconds. Final gate is rerunning with that fix and writable caches; formatting and diff checks are clean.
Final gate passed strict clippy with the direct-array fix and is proceeding through workspace tests. No further implementation changes are planned.
The final gate completed Rust workspace tests, host no_std checks, docs, and the microcontroller build; Go lint is now running with writable caches.
Go staticcheck and golangci-lint passed with zero issues. The final gate is running Go race tests and one-pass benchmarks; all Rust/C checks passed.
Go race tests and benchmarks passed. The remaining gate step cross-builds the Go package for the declared platform targets.
Completed: final tools/gate.sh exited zero and ended GATE GREEN, including all 97 C unit tests, strict workspace lints, no_std checks, docs, Go race tests, and platform cross builds. Work is ready for the launcher; no git writes or publishing performed.
