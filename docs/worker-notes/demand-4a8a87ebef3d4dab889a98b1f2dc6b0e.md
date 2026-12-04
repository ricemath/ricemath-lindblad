I will inspect the C API zero initialization helper and text-copy loop under the repository rules.
I will add only permitted test coverage and a mutation report, preserving production code.
I will check the listed mutations, then run focused tests and the project gate.
The full mutation run found 54 candidates; zeros is equivalent for both sealed float types, and text division by one has no loop limit. Added private helper tests and the equivalence/timeout report.
The initial mutation baseline failed because /tmp is full; retried with TMPDIR inside the checkout target directory and incremental compilation disabled. Formatting passed; focused tests are compiling.
Both focused tests passed in 0.00s. Clippy requested explicit empty-array assertions; corrected them without lint exceptions and restarted the gate. Mutation baseline now passes using checkout-local temporary storage.
Scope review confirms only the existing cfg(test) module, the mutation report and required worker notes changed; the full mutation campaign and gate continue.
- 2026-12-04T04:13:16Z launcher: no commit for 60 s; 249 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-1-zeros.md, docs/worker-notes/demand-4a8a87ebef3d4dab889a98b1f2dc6b0e.md.
Mutation testing reproduced the text /= timeout; formatting, Clippy and lint checks passed. The gate is checking the C files while the mutation campaign continues.
C, JavaScript, Python and shell checks passed; the gate reached workspace tests. No further code edits are needed while verification runs.
Workspace test compilation and the remaining mutation builds are still running; no new failures have been reported.
- 2026-12-04T04:16:23Z launcher: no commit for 60 s; 436 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-1-zeros.md, docs/worker-notes/demand-4a8a87ebef3d4dab889a98b1f2dc6b0e.md.
The long-running checks remain active without further output; temporary storage in target has ample space. Waiting for their final summaries before recording validation results.
