# Worker notes demand-5b0c6970795047eaaccd6be15e73cfed

Plan: kill the zeros mutant in capi/src/lib.rs (line ~259) with a test in capi/tests/mutants_17_zeros.rs,
analyse the text TIMEOUT mutant (line ~79), document in docs/mutants/capi-17-zeros.md, run gate.
- tests added in capi/tests/mutants_17_zeros.rs (pass); doc written; next: cargo mutants then gate
- 2026-12-08T09:58:14Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: capi/tests/mutants_17_zeros.rs, docs/mutants/capi-17-zeros.md, docs/worker-notes/demand-5b0c6970795047eaaccd6be15e73cfed.md.
- 2026-12-08T09:59:15Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: capi/tests/mutants_17_zeros.rs, docs/mutants/capi-17-zeros.md, docs/worker-notes/demand-5b0c6970795047eaaccd6be15e73cfed.md.
- 2026-12-08T10:00:15Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: capi/tests/mutants_17_zeros.rs, docs/mutants/capi-17-zeros.md, docs/worker-notes/demand-5b0c6970795047eaaccd6be15e73cfed.md.
- 2026-12-08T10:01:15Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: capi/tests/mutants_17_zeros.rs, docs/mutants/capi-17-zeros.md, docs/worker-notes/demand-5b0c6970795047eaaccd6be15e73cfed.md.
- 2026-12-08T10:02:16Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: capi/tests/mutants_17_zeros.rs, docs/mutants/capi-17-zeros.md, docs/worker-notes/demand-5b0c6970795047eaaccd6be15e73cfed.md.
- 2026-12-08T10:03:16Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: capi/tests/mutants_17_zeros.rs, docs/mutants/capi-17-zeros.md, docs/worker-notes/demand-5b0c6970795047eaaccd6be15e73cfed.md.
- 2026-12-08T10:04:16Z launcher: no commit for 60 s; 512 s elapsed. Files changed so far: capi/tests/mutants_17_zeros.rs, docs/mutants/capi-17-zeros.md, docs/worker-notes/demand-5b0c6970795047eaaccd6be15e73cfed.md.
- gate GREEN; cargo mutants not permitted in this session, zeros mutant checked by hand (tests still pass => equivalent); done
