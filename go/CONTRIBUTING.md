# Contributing

The Go code is a port. Behaviour comes from the Rust crate and from `spec/` of this repository. A change starts there.

## Test

- In go/, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for all checks. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint` (settings in `.golangci.yml`). The gate also builds for five targets. The Go code uses the standard library only: go.mod has no `require` line and there is no go.sum.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository. The gate checks this. Never edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-lindblad/issues.
