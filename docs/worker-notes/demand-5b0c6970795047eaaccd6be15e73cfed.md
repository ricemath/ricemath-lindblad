# Worker notes demand-5b0c6970795047eaaccd6be15e73cfed

Plan: kill the zeros mutant in capi/src/lib.rs (line ~259) with a test in capi/tests/mutants_17_zeros.rs,
analyse the text TIMEOUT mutant (line ~79), document in docs/mutants/capi-17-zeros.md, run gate.
- tests added in capi/tests/mutants_17_zeros.rs (pass); doc written; next: cargo mutants then gate
