Implement Python part 2 through the existing ctypes prototype table and factory.
Read project rules and inspect the current package and C exports before editing.
Add table-driven bit checks for both precisions and C-detail error coverage.
Run focused Python checks and the declared project gate; leave git writes to the launcher.
The index has no Python/Rust entries; read package and C exports directly. Initial test cannot collect until the C library is built; building it before proving missing exports.
All 48 exports failed before implementation. Added exports, stubs and complex scalar marshalling; 654 focused checks passed in 8.16 seconds against Rust hex replay. Adding exact C error-detail comparisons before lint and gate.
Expanded tests cover all replay rows and compare exact C status, field, reason, position and optional numeric details for each module. Corrected the invalid-time test: propagator supports negative time, so use NaN. Resolving strict lint checks before the gate.
Exact C-detail comparisons pass for all six modules and both precisions. Immutable input tests exposed uniforms being copied back as an output; excluded uniforms from copy-back and corrected its stub to Sequence[float]. Gate is running.
Reviewed the final binding diff: only package exports, scalar marshalling, uniform input handling, stubs and the new test file changed. Rust standard/no_std tests and documentation passed; gate continues through language bindings.
The gate stopped because staticcheck attempted to write its default cache outside the writable sandbox. Rerun with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp; no project configuration changes.
