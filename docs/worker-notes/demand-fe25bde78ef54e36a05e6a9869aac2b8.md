Plan: fix the vet error at go/operators_test.go (untyped NewComplex args inferred int), then run gate.
Done: fixed NewComplex(64.0, 1.0) and NewComplex[T](0, 1); vet and build pass; Rust parts of gate pass.
Open: the gate step "gofumpt -l and goimports -l" still lists go/propagate_test.go. I cannot run gofumpt directly (permission prompt not allowed).
Tried: expanded both table literals one row per line, checked trailing whitespace, alignment, EOF newline. Cause not found.
Next: someone with gofumpt access should run `gofumpt -w go/propagate_test.go`; then run the Go tests and the gate.
