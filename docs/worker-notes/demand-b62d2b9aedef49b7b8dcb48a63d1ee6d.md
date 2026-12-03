Repair attempt: reduce the Go documentation change to the 400-line budget.
Inspect the existing examples and document checks, preserving their coverage.
Run focused Go tests and the declared project gate; leave git writes to the launcher.
Focused examples and document checks passed before editing; consolidating prose while preserving checked snippets and tables.
Reduced task files to 377 lines by consolidating prose and simplifying AST traversal; focused race tests pass and changed output fails with its document line. Running the full gate next.
The output mutation correctly failed at docs/go.md:175 and was restored; gate fixture, specification, format, lint, and Rust checks are passing so far.
Gate stopped at staticcheck because its default cache is read-only; rerunning unchanged gate with XDG and golangci-lint caches under /tmp.
Complete: 385 added lines including these notes, below 400; focused race tests and output mutation check passed; full gate exited 0 with GATE GREEN using writable temporary caches.
