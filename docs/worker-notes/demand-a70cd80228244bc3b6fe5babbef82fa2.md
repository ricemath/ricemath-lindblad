Implement the part 4 C ABI wrappers and unit tests in capi/src/lib.rs.
Read the repository plan, provenance rules, and existing ABI conventions before changes.
Write failing tests first, verify core bit parity and error/output behavior for both precisions.
Run the focused C library tests and the declared gate; leave all work on disk for the launcher.
Read the ABI helpers and core contracts; wrappers will stage complex outputs and expose trajectory scalar results through separate output pointers, matching existing ABI practice.
