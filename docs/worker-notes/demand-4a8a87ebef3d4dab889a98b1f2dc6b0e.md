I will inspect the C API zero initialization helper and text-copy loop under the repository rules.
I will add only permitted test coverage and a mutation report, preserving production code.
I will check the listed mutations, then run focused tests and the project gate.
The full mutation run found 54 candidates; zeros is equivalent for both sealed float types, and text division by one has no loop limit. Added private helper tests and the equivalence/timeout report.
