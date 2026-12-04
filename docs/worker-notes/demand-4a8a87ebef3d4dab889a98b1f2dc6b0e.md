I will inspect the C API zero initialization helper and text-copy loop under the repository rules.
I will add only permitted test coverage and a mutation report, preserving production code.
I will check the listed mutations, then run focused tests and the project gate.
The full mutation run found 54 candidates; zeros is equivalent for both sealed float types, and text division by one has no loop limit. Added private helper tests and the equivalence/timeout report.
The initial mutation baseline failed because /tmp is full; retried with TMPDIR inside the checkout target directory and incremental compilation disabled. Formatting passed; focused tests are compiling.
Both focused tests passed in 0.00s. Clippy requested explicit empty-array assertions; corrected them without lint exceptions and restarted the gate. Mutation baseline now passes using checkout-local temporary storage.
Scope review confirms only the existing cfg(test) module, the mutation report and required worker notes changed; the full mutation campaign and gate continue.
